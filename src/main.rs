//! NovOS — The Car Enthusiast's OS

#![no_std]
#![no_main]
#![feature(alloc_error_handler)]
#![allow(dead_code)]
#![allow(static_mut_refs)]
#![allow(function_casts_as_integer)]
#![allow(unused_imports)]
#![allow(unused_variables)]
#![allow(unused_mut)]

extern crate alloc;

use core::arch::global_asm;
use core::sync::atomic::{AtomicBool, Ordering};

pub static USE_LEGACY_DASHBOARD: AtomicBool = AtomicBool::new(false);

pub mod ik;
use ik::timer;
use ik::drivers::keyboard;
use ik::drivers::serial;
use ik::drivers::mouse;
use ik::drivers::framebuffer;
use ik::multiboot2;
use ik::scheduler;
use ik::drivers::vga;
use ik::drivers::ata;
use ik::drivers::usb;
use ik::drivers::sb16;
use ik::drivers::speaker;

mod font;
mod ui;
pub mod nov;
pub mod obd;
pub mod fs;
mod net;
pub mod assets;
pub mod objects;
pub mod voice;
pub mod ncl;
pub mod ndl;
pub mod apps;
pub mod wm;
pub mod platform;
pub mod runtime;
pub mod novui;

global_asm!(include_str!("ik/boot.s"));

#[no_mangle]
pub extern "C" fn kernel_main(mb2_magic: u64, mb2_info: u64) -> ! {
    ik::boot(mb2_magic, mb2_info);

    ncl::init();         // NovOS Communication Layer — must be before fs::init so config loads
    fs::init();

    // NDL init — after fs so accent config loads
    ndl::init();

    // Runtime layer — manifest, registry, permissions, lifecycle, IPC
    runtime::init();

    if ata::init() {
        match fs::persist::load_from_disk() {
            Ok(n) => {
                serial::print("FS: Restored ");
                serial::print(&alloc::format!("{}", n));
                serial::print(" files from disk.\n");
            }
            Err(_) => {
                serial::print("FS: No prior disk snapshot — using defaults.\n");
            }
        }
    }

    nov::init();
    objects::init();
    voice::init();
    net::init();
    usb::init();
    obd::init();
    mouse::init();

    if sb16::init() {
        serial::print("SB16: SoundBlaster 16 DSP Initialized.\n");
    } else {
        serial::print("SB16: SoundBlaster 16 DSP not found.\n");
    }

    if let Ok(theme_bytes) = fs::read_file("/config/theme.txt") {
        if let Ok(theme_str) = core::str::from_utf8(&theme_bytes) {
            ui::set_theme_by_name(theme_str);
        }
    }

    // Load NCL level from config (after VFS is ready)
    ncl::load_from_config();



    let fb_ready = framebuffer::FB.lock().ready;

    if fb_ready {
        ui::boot_anim::run();

        // Init Window Manager with actual screen dimensions
        let (fb_w, fb_h) = { let fb = framebuffer::FB.lock(); (fb.width, fb.height) };
        wm::init(fb_w, fb_h);

        ui::draw_boot_screen();

        {
            let mut shell = ui::SHELL.lock();
            shell.push_line("NOV: Engine running. All stages active.", 0x00_00_FF_88);
            shell.push_line("NOV: Type 'help' for commands.", 0x00_88_88_88);
            if fs::persist::disk_available() {
                shell.push_line("NOV: ATA disk attached — use 'sync' to persist.", 0x00_88_FF_00);
            }
            // Show NCL level on boot
            use alloc::format;
            let level_msg = format!("NOV: Experience level — {} | type 'level' to change",
                ncl::current_level().name());
            shell.push_line(&level_msg, 0x00_FF_DD_00);
            let ndl_msg = format!("NDL: {} active | accent: {}", ndl::principles::version(), ndl::ACCENT.lock().name());
            shell.push_line(&ndl_msg, ndl::accent());
        }

        ui::draw_boot_screen();
        serial::print("NovOS: entering interactive loop\n");

        // Enable preemptive scheduler now that all init is complete
        scheduler::enable();

        ui::desktop::init();

        let mut last_frame_tick = timer::ticks();

        loop {
            net::poll();
            obd::tick();

            // Process event bus
            platform::events::process_all();

            // Tick notification center (expire toasts)
            platform::notify::tick();

            if let Some(c) = crate::ik::interrupts::without_interrupts(|| keyboard::INPUT_BUFFER.lock().pop()) {
                if !USE_LEGACY_DASHBOARD.load(Ordering::SeqCst) {
                    ui::input::InputManager::handle_key(c);
                } else {
                    // Legacy UI Input Routing
                    if c == 0x01 { 
                        ui::nova::open();
                        ui::draw_boot_screen();
                    } else if ui::nova::is_open() {
                        ui::nova::handle_key(c);
                        ui::draw_boot_screen();
                    } else if c == b'\t' {
                        ui::cycle_tab();
                        ui::draw_boot_screen();
                    } else {
                        apps::handle_key(c);
                        ui::SHELL.lock().handle_key(c);
                        let fb = framebuffer::FB.lock();
                        let w = fb.width;
                        drop(fb);
                        ui::SHELL.lock().draw(20, 370, w - 40, 160);
                    }
                }
            }

            if let Some(c) = serial::read_byte() {
                let mapped = if c == b'\r' { b'\n' } else { c };
                if mapped == b'\t' {
                    ui::cycle_tab();
                    ui::draw_boot_screen();
                } else {
                    if USE_LEGACY_DASHBOARD.load(Ordering::SeqCst) {
                        ui::SHELL.lock().handle_key(mapped);
                        let fb = framebuffer::FB.lock();
                        let w = fb.width;
                        drop(fb);
                        ui::SHELL.lock().draw(20, 370, w - 40, 160);
                    }
                }
            }

            // Route mouse through Window Manager
            {
                let (mx, my, btn) = crate::ik::interrupts::without_interrupts(|| {
                    let mx = *mouse::MOUSE_X.lock() as i32;
                    let my = *mouse::MOUSE_Y.lock() as i32;
                    let btn = *mouse::LEFT_DOWN.lock();
                    (mx, my, btn)
                });
                wm::handle_mouse(mx, my, btn);
            }

            let now = timer::ticks();
            if now.wrapping_sub(last_frame_tick) >= 3 {
                last_frame_tick = now;
                let frames = now / 3;
                
                if USE_LEGACY_DASHBOARD.load(Ordering::SeqCst) {
                    if *ui::CURRENT_TAB.lock() == ui::AppTab::Dashboard {
                        ui::draw_dashboard_gauges(frames);
                    }
                } else {
                    ui::desktop::tick(frames);
                    // trigger redraw for desktop
                    ui::request_redraw();
                }
                crate::speaker::music::tick(frames);
            }

            let redraw = crate::ik::interrupts::without_interrupts(|| {
                let mut req = ui::REDRAW_REQUESTED.lock();
                if *req {
                    *req = false;
                    true
                } else {
                    false
                }
            });
            if redraw {
                if USE_LEGACY_DASHBOARD.load(Ordering::SeqCst) {
                    ui::draw_boot_screen();
                } else {
                    ui::desktop::draw();
                    wm::draw();
                    ui::nova::draw();
                    apps::draw_all();
                    ui::draw_cursor();
                }
            }

            unsafe { core::arch::asm!("hlt") };
        }
    } else {
        serial::print("NovOS: no framebuffer — falling back to VGA text\n");
        vga::clear();
        vga::print_colored("NovOS — Graphical mode unavailable\n",
            vga::Color::Yellow, vga::Color::Black);
        vga::print_colored("Framebuffer not provided by bootloader.\n",
            vga::Color::LightGray, vga::Color::Black);
        vga::print_colored("Try: qemu ... -vga std\n",
            vga::Color::DarkGray, vga::Color::Black);
    }

    loop {
        unsafe { core::arch::asm!("hlt") };
    }
}
