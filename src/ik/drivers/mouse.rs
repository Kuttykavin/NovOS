//! PS/2 Mouse Driver

use crate::ik::interrupts::{inb, outb};
use spin::Mutex;

pub static MOUSE_X: Mutex<u32> = Mutex::new(512);
pub static MOUSE_Y: Mutex<u32> = Mutex::new(384);
pub static LEFT_CLICK: Mutex<bool> = Mutex::new(false);
pub static LEFT_DOWN: Mutex<bool> = Mutex::new(false);

pub fn consume_click() -> bool {
    let mut lc = LEFT_CLICK.lock();
    let clicked = *lc;
    *lc = false;
    clicked
}

pub fn is_left_down() -> bool {
    *LEFT_DOWN.lock()
}

static mut MOUSE_CYCLE: u8 = 0;
static mut MOUSE_BYTE: [u8; 3] = [0; 3];

pub fn init() {
    unsafe {
        // Enable auxiliary mouse device
        wait_write();
        outb(0x64, 0xA8);
        
        // Read Compaq status byte
        wait_write();
        outb(0x64, 0x20);
        wait_read();
        let mut status = inb(0x60);
        
        // Enable IRQ12
        status |= 2;
        // Clear disable mouse clock bit
        status &= !0x20;
        
        // Write Compaq status byte
        wait_write();
        outb(0x64, 0x60);
        wait_write();
        outb(0x60, status);
        
        // Set default settings
        mouse_write(0xF6);
        mouse_read(); // ACK
        
        // Enable data reporting
        mouse_write(0xF4);
        mouse_read(); // ACK
    }
    crate::serial::print("Mouse: PS/2 mouse initialized.\n");
}

unsafe fn wait_write() {
    for _ in 0..100000 {
        if (inb(0x64) & 2) == 0 { return; }
    }
}

unsafe fn wait_read() {
    for _ in 0..100000 {
        if (inb(0x64) & 1) != 0 { return; }
    }
}

unsafe fn mouse_write(cmd: u8) {
    wait_write();
    outb(0x64, 0xD4);
    wait_write();
    outb(0x60, cmd);
}

unsafe fn mouse_read() -> u8 {
    wait_read();
    inb(0x60)
}

pub fn handle_interrupt() {
    unsafe {
        let status = inb(0x64);
        if (status & 0x01) == 0 {
            return; // No data
        }
        if (status & 0x20) == 0 {
            // Not a mouse packet, maybe keyboard? Ignore.
            return;
        }

        let b = inb(0x60);

        match MOUSE_CYCLE {
            0 => {
                if (b & 0x08) != 0 {
                    MOUSE_BYTE[0] = b;
                    MOUSE_CYCLE = 1;
                }
            }
            1 => {
                MOUSE_BYTE[1] = b;
                MOUSE_CYCLE = 2;
            }
            2 => {
                MOUSE_BYTE[2] = b;
                MOUSE_CYCLE = 0;

                let flags = MOUSE_BYTE[0];
                let mut dx = MOUSE_BYTE[1] as i32;
                let mut dy = MOUSE_BYTE[2] as i32;

                // Handle sign bits
                if (flags & 0x10) != 0 { dx |= !0xFF; }
                if (flags & 0x20) != 0 { dy |= !0xFF; }

                // The Y axis is inverted in PS/2 relative to screen
                dy = -dy;

                let left = (flags & 0x01) != 0;

                let mut mx = MOUSE_X.lock();
                let mut my = MOUSE_Y.lock();
                let mut lc = LEFT_CLICK.lock();
                let mut ld = LEFT_DOWN.lock();

                if left && !*ld {
                    *lc = true; // One-shot click
                }
                *ld = left; // Continuous held state

                let w = crate::framebuffer::FB_WIDTH.load(core::sync::atomic::Ordering::Relaxed);
                let h = crate::framebuffer::FB_HEIGHT.load(core::sync::atomic::Ordering::Relaxed);

                // Add dx/dy to coordinates
                let new_x = (*mx as i32 + dx).max(0).min(w as i32 - 1);
                let new_y = (*my as i32 + dy).max(0).min(h as i32 - 1);
                
                *mx = new_x as u32;
                *my = new_y as u32;

                crate::ui::request_redraw();
            }
            _ => { MOUSE_CYCLE = 0; }
        }
    }
}
