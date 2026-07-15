//! NovOS Graphical UI — Advanced Dashboard & Cluster
//!
//! Features circular gauges, real-time sensor updates, and tab subviews.

pub mod shell;
pub mod boot_anim;
pub mod dce;
pub mod desktop;
pub mod nova;
pub mod input;
pub mod dock;
pub mod widgets;

use crate::framebuffer::{FB, color};
use shell::Shell;
use spin::Mutex;
use alloc::string::String;
use alloc::format;

/// Global shell state
pub static SHELL: Mutex<Shell> = Mutex::new(Shell::new());

#[derive(Clone, Copy, PartialEq)]
pub enum AppTab {
    Dashboard,
    Garage,
    Diagnostics,
    Settings,
    Tuning,
    Files,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ThemeColor {
    Cyan,
    Orange,
    Red,
    Green,
}

pub static CURRENT_TAB: Mutex<AppTab> = Mutex::new(AppTab::Dashboard);
pub static ACTIVE_THEME: Mutex<ThemeColor> = Mutex::new(ThemeColor::Cyan);
pub static REDRAW_REQUESTED: Mutex<bool> = Mutex::new(false);

#[derive(Clone, Copy)]
pub struct AppWindow {
    pub app_type: AppTab,
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub visible: bool,
}

pub static WINDOWS: Mutex<[AppWindow; 5]> = Mutex::new([
    AppWindow { app_type: AppTab::Garage,      x: 100, y: 100, w: 600, h: 400, visible: false },
    AppWindow { app_type: AppTab::Diagnostics, x: 150, y: 120, w: 600, h: 400, visible: false },
    AppWindow { app_type: AppTab::Tuning,      x: 200, y: 140, w: 500, h: 320, visible: false },
    AppWindow { app_type: AppTab::Settings,    x: 250, y: 160, w: 700, h: 350, visible: false },
    AppWindow { app_type: AppTab::Files,       x: 300, y: 180, w: 400, h: 500, visible: false },
]);

// Track dragging state: Option<(window_index, offset_x, offset_y)>
pub static DRAG_STATE: Mutex<Option<(AppTab, i32, i32)>> = Mutex::new(None);

pub fn request_redraw() {
    crate::ik::interrupts::without_interrupts(|| {
        *REDRAW_REQUESTED.lock() = true;
    });
}

pub fn get_theme_color() -> u32 {
    crate::ndl::accent()
}

pub fn set_theme_by_name(name: &str) -> bool {
    if let Some(a) = crate::ndl::AccentColor::from_name(name) {
        crate::ndl::set_accent(a);
        // Keep legacy ACTIVE_THEME in sync for any code still using it
        let mut theme = ACTIVE_THEME.lock();
        *theme = match a {
            crate::ndl::AccentColor::Red    => ThemeColor::Red,
            crate::ndl::AccentColor::Yellow => ThemeColor::Cyan,
            crate::ndl::AccentColor::Orange => ThemeColor::Orange,
            crate::ndl::AccentColor::Green  => ThemeColor::Green,
            _                               => ThemeColor::Cyan,
        };
        true
    } else {
        // Legacy names
        let mut theme = ACTIVE_THEME.lock();
        match name.trim() {
            "cyan"   => { *theme = ThemeColor::Cyan;   crate::ndl::set_accent(crate::ndl::AccentColor::Blue);   true }
            "orange" => { *theme = ThemeColor::Orange; crate::ndl::set_accent(crate::ndl::AccentColor::Orange); true }
            "red"    => { *theme = ThemeColor::Red;    crate::ndl::set_accent(crate::ndl::AccentColor::Red);    true }
            "green"  => { *theme = ThemeColor::Green;  crate::ndl::set_accent(crate::ndl::AccentColor::Green);  true }
            _ => false,
        }
    }
}

pub fn cycle_tab() {
    let mut tab = CURRENT_TAB.lock();
    *tab = match *tab {
        AppTab::Dashboard => AppTab::Garage,
        AppTab::Garage => AppTab::Diagnostics,
        AppTab::Diagnostics => AppTab::Tuning,
        AppTab::Tuning => AppTab::Settings,
        AppTab::Settings => AppTab::Files,
        AppTab::Files => AppTab::Dashboard,
    };
}

pub fn draw_boot_screen() {
    let start_ticks = crate::ik::timer::ticks();

    let fb = FB.lock();
    if !fb.ready { return; }
    drop(fb);

    draw_background();
    draw_header();

    // Dashboard (wallpaper layer)
    draw_dashboard_view();

    // WM draws all registered windows + dock
    crate::wm::draw();

    // App windows (file explorer etc.)
    crate::apps::draw_all();

    draw_nov_panel();
    draw_status_bar();
    draw_cursor();

    let end_ticks = crate::ik::timer::ticks();
    let frame_ms = (end_ticks.saturating_sub(start_ticks)) * 10;
    crate::runtime::metrics::METRICS.record_frame_time(frame_ms);
}

fn draw_window(win: &AppWindow) {
    let fb = FB.lock();
    let theme_col = get_theme_color();
    
    // Window Border
    fb.fill_rect(win.x as u32, win.y as u32, win.w, win.h, color::MID_GRAY);
    fb.draw_rect(win.x as u32, win.y as u32, win.w, win.h, theme_col);
    
    // Title Bar
    fb.fill_rect(win.x as u32, win.y as u32, win.w, 24, theme_col);
    
    let title = match win.app_type {
        AppTab::Garage => "GARAGE DATABASE",
        AppTab::Diagnostics => "SYSTEM DIAGNOSTICS",
        AppTab::Tuning => "ECU TUNING",
        AppTab::Settings => "SYSTEM SETTINGS",
        AppTab::Files => "FILE EXPLORER",
        AppTab::Dashboard => "DASHBOARD",
    };
    fb.draw_str(win.x as u32 + 8, win.y as u32 + 4, title, color::BLACK, theme_col);
    
    // Draw content area
    let cx = win.x as u32;
    let cy = win.y as u32 + 24;
    let cw = win.w;
    let ch = win.h - 24;
    
    // We drop the lock before calling content functions which might grab it
    drop(fb);
    
    match win.app_type {
        AppTab::Garage      => draw_garage_view(cx, cy, cw, ch),
        AppTab::Diagnostics => draw_diagnostics_view(cx, cy, cw, ch),
        AppTab::Tuning      => draw_tuning_view(cx, cy, cw, ch),
        AppTab::Settings    => draw_settings_view(cx, cy, cw, ch),
        AppTab::Files       => draw_files_view(cx, cy, cw, ch),
        _ => {}
    }
}

static PREV_LEFT_DOWN: spin::Mutex<bool> = spin::Mutex::new(false);

pub fn handle_mouse_click() {
    let (mx, my, left_down) = crate::ik::interrupts::without_interrupts(|| {
        let mx = *crate::mouse::MOUSE_X.lock() as i32;
        let my = *crate::mouse::MOUSE_Y.lock() as i32;
        let left_down = *crate::mouse::LEFT_DOWN.lock();
        (mx, my, left_down)
    });
    
    let mut prev = PREV_LEFT_DOWN.lock();
    let just_pressed = left_down && !*prev;
    let just_released = !left_down && *prev;
    *prev = left_down;
    
    let mut drag_state = DRAG_STATE.lock();
    let mut windows = WINDOWS.lock();

    if just_released {
        *drag_state = None;
    }

    if left_down && drag_state.is_some() {
        let (app_type, off_x, off_y) = drag_state.unwrap();
        // Find window and update position
        for win in windows.iter_mut() {
            if win.app_type == app_type {
                win.x = mx - off_x;
                win.y = my - off_y;
                request_redraw();
                break;
            }
        }
        return; // Skip other click logic while dragging
    }

    // Also process standard consume_click to avoid queue buildup
    crate::ik::interrupts::without_interrupts(|| {
        let _ = crate::mouse::consume_click();
    });

    if just_pressed {
        // Check Header buttons (Y: 12-38)
        if my >= 12 && my <= 38 {
            let tabs = ["DASHBOARD", "GARAGE", "DIAGNOSTICS", "TUNING", "SETTINGS", "FILES"];
            let mut start_x = 100i32;
            for (i, name) in tabs.iter().enumerate() {
                let btn_w = (name.len() as i32 * 8) + 16;
                if mx >= start_x && mx <= start_x + btn_w {
                    let target = match i {
                        0 => AppTab::Dashboard,
                        1 => AppTab::Garage,
                        2 => AppTab::Diagnostics,
                        3 => AppTab::Tuning,
                        4 => AppTab::Settings,
                        _ => AppTab::Files,
                    };
                    
                    // Toggle visibility of the target window (or focus if already visible)
                    let mut found_idx = None;
                    for (idx, win) in windows.iter().enumerate() {
                        if win.app_type == target {
                            found_idx = Some(idx);
                            break;
                        }
                    }
                    
                    if let Some(idx) = found_idx {
                        if !windows[idx].visible {
                            windows[idx].visible = true;
                        } else {
                            // If it's already top, maybe toggle? Let's just focus it.
                        }
                        
                        // Bring to front
                        let w = windows[idx];
                        for j in idx..4 {
                            windows[j] = windows[j+1];
                        }
                        windows[4] = w;
                        request_redraw();
                    }
                    return;
                }
                start_x += btn_w + 8;
            }
        }

        // Check Windows (reverse order for Z-index)
        let mut clicked_win_idx = None;
        let mut hit_title = false;
        
        for i in (0..5).rev() {
            let win = &windows[i];
            if !win.visible { continue; }
            
            if mx >= win.x && mx <= win.x + win.w as i32 &&
               my >= win.y && my <= win.y + win.h as i32 {
                
                clicked_win_idx = Some(i);
                if my <= win.y + 24 {
                    hit_title = true;
                }
                break;
            }
        }

        if let Some(idx) = clicked_win_idx {
            // Bring window to front
            let w = windows[idx];
            for j in idx..4 {
                windows[j] = windows[j+1];
            }
            windows[4] = w;
            
            let front_win = &windows[4];
            
            if hit_title {
                *drag_state = Some((front_win.app_type, mx - front_win.x, my - front_win.y));
            } else {
                // Pass click to window's sub-handler
                let px = front_win.x as u32;
                let py = front_win.y as u32 + 24;
                if front_win.app_type == AppTab::Tuning {
                    handle_tuning_clicks(mx as u32, my as u32, px, py);
                } else if front_win.app_type == AppTab::Files {
                    handle_files_clicks(mx as u32, my as u32, px, py);
                } else if front_win.app_type == AppTab::Garage {
                    handle_garage_clicks(mx as u32, my as u32, px, py);
                }
            }
            request_redraw();
        }
    }
}

pub fn draw_cursor() {
    let fb = FB.lock();
    if !fb.ready { return; }
    let (mx, my) = crate::ik::interrupts::without_interrupts(|| {
        (*crate::mouse::MOUSE_X.lock(), *crate::mouse::MOUSE_Y.lock())
    });
    let theme_col = get_theme_color();

    // Draw a sharp crosshair cursor
    for i in 0..10 {
        if mx + i < fb.width { fb.put_pixel(mx + i, my, theme_col); }
        if mx >= i { fb.put_pixel(mx - i, my, theme_col); }
        if my + i < fb.height { fb.put_pixel(mx, my + i, theme_col); }
        if my >= i { fb.put_pixel(mx, my - i, theme_col); }
    }
    fb.put_pixel(mx, my, color::WHITE);
}

fn draw_background() {
    let fb = FB.lock();
    crate::ndl::draw_desktop_bg(&fb);
}

fn draw_header() {
    let fb = FB.lock();
    let w = fb.width;
    drop(fb);
    let fb = FB.lock();

    // NDL header
    crate::ndl::draw_header(&fb, "NovOS", &{
        use alloc::format;
        let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
        if let Some(idx) = selected_opt {
            let db = crate::nov::GARAGE.lock();
            if idx > 0 && idx <= db.vehicles.len() {
                format!("SCANNING: {}", db.vehicles[idx - 1].model)
            } else {
                alloc::string::String::from("No vehicle selected")
            }
        } else {
            alloc::string::String::from("No vehicle selected")
        }
    });

    // Navigation tabs — NDL styled
    let acc = crate::ndl::accent();
    let tabs = ["DASHBOARD", "GARAGE", "DIAGNOSTICS", "TUNING", "SETTINGS", "FILES"];
    let active_tab = *CURRENT_TAB.lock();

    let mut start_x = 100u32;
    for (i, name) in tabs.iter().enumerate() {
        let is_active = match (i, active_tab) {
            (0, AppTab::Dashboard)   => true,
            (1, AppTab::Garage)      => true,
            (2, AppTab::Diagnostics) => true,
            (3, AppTab::Tuning)      => true,
            (4, AppTab::Settings)    => true,
            (5, AppTab::Files)       => true,
            _ => false,
        };

        let btn_w = (name.len() as u32 * 8) + crate::ndl::spacing::MD * 2;
        let tab_y = 10u32;
        let tab_h = crate::ndl::component::HEADER_H - 20;

        if is_active {
            // Active tab — accent bottom border, elevated bg
            fb.fill_rect(start_x, tab_y, btn_w, tab_h, crate::ndl::color::SURFACE_3);
            fb.hline(start_x, tab_y + tab_h - 2, btn_w, acc);
            fb.draw_str(start_x + crate::ndl::spacing::MD, tab_y + (tab_h - 16) / 2, name, acc, crate::ndl::color::TRANSPARENT);
        } else {
            fb.draw_str(start_x + crate::ndl::spacing::MD, tab_y + (tab_h - 16) / 2, name, color::LIGHT_GRAY, crate::ndl::color::TRANSPARENT);
        }

        start_x += btn_w + crate::ndl::spacing::XS;
    }
}

/// Dynamic Dashboard cluster with live animated needle sweeps
fn draw_dashboard_view() {
    // Left empty for draw_dashboard_gauges (called in tick loop)
}

pub fn draw_dashboard_gauges(ticks: u64) {
    let fb = FB.lock();
    let theme_col = get_theme_color();

    let panel_x = 20u32;
    let panel_y = 70u32;
    let panel_w = fb.width - 40;
    let panel_h = 280u32;

    // Draw panel frame
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);
    fb.fill_rect(panel_x + 1, panel_y + 1, panel_w - 2, panel_h - 2, 0x00_05_03_0A);

    // Subtle gauge background decorations
    for y in (panel_y + 10..panel_y + panel_h - 10).step_by(20) {
        fb.hline(panel_x + 10, y, panel_w - 20, 0x00_12_05_1A);
    }

    // Determine simulation state based on selected vehicle
    let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
    let has_car = selected_opt.is_some();

    // 1. Calculate values with sinus fluctuations
    let (rpm, speed, boost_psi) = if has_car {
        let fluc = crate::ndl::components::SIN[(ticks as usize * 4) % 360] * 40 / 1000;
        let rpm_val = (2100 + fluc) as u32;

        let speed_fluc = crate::ndl::components::SIN[(ticks as usize * 2) % 360] * 2 / 1000;
        let speed_val = (65 + speed_fluc) as u32;

        let target_boost = *crate::obd::TARGET_BOOST_PSI.lock() as i32;
        let boost_fluc = crate::ndl::components::SIN[(ticks as usize * 6) % 360] * (target_boost * 4 / 14) / 1000;
        let boost_val = target_boost + boost_fluc - 5; // Simulates holding target - 5 under load

        (rpm_val, speed_val, boost_val)
    } else {
        (0, 0, -12) // Key-on engine-off manifold vacuum
    };

    // 2. Render Left Gauge: Tachometer (0-8k RPM)
    let tc_x = panel_x + 160;
    let tc_y = panel_y + 140;
    let r = 85u32;
    let dash = crate::ncl::dash_labels();
    fb.draw_str(tc_x - 30, tc_y + 25, dash.rpm, color::LIGHT_GRAY, TRANSPARENT_BG);
    fb.draw_str(tc_x - 15, tc_y + 42, "x1000", theme_col, TRANSPARENT_BG);
    draw_gauge_face(&fb, tc_x, tc_y, r, &["0", "1", "2", "3", "4", "5", "6", "7", "8"], 7);
    let rpm_angle = 225 - ((rpm as i32 * 270) / 8000);
    draw_gauge_needle(&fb, tc_x, tc_y, r - 8, rpm_angle, 0x00_00_77_FF);

    let rpm_str = alloc::format!("{:04} {}", rpm, dash.rpm);
    fb.draw_str(tc_x - 30, tc_y - 10, &rpm_str, color::WHITE, TRANSPARENT_BG);

    // 3. Render Right Gauge: Speedometer
    let sp_x = panel_x + 440;
    let sp_y = panel_y + 140;
    fb.draw_str(sp_x - 35, sp_y + 25, "SPEEDOMETER", color::LIGHT_GRAY, TRANSPARENT_BG);
    fb.draw_str(sp_x - 15, sp_y + 42, dash.speed, theme_col, TRANSPARENT_BG);
    draw_gauge_face(&fb, sp_x, sp_y, r, &["0", "30", "60", "90", "120", "150", "180"], 5);
    let speed_angle = 225 - ((speed as i32 * 270) / 180);
    draw_gauge_needle(&fb, sp_x, sp_y, r - 8, speed_angle, 0x00_00_77_FF);

    let speed_str = alloc::format!("{:03} {}", speed, dash.speed);
    fb.draw_str(sp_x - 25, sp_y - 10, &speed_str, color::WHITE, TRANSPARENT_BG);

    // 4. Boost gauge
    let b_x = panel_x + 650;
    let b_y = panel_y + 100;
    let br = 45u32;
    fb.draw_str(b_x - 16, b_y + 20, dash.boost, color::LIGHT_GRAY, TRANSPARENT_BG);
    draw_gauge_face(&fb, b_x, b_y, br, &["-10", "0", "10", "20", "30"], 4);
    let boost_angle = 225 - (((boost_psi + 10) * 270) / 40);
    draw_gauge_needle(&fb, b_x, b_y, br - 5, boost_angle, color::NOV_GREEN);

    let boost_str = alloc::format!("{:+02} PSI", boost_psi);
    fb.draw_str(b_x - 20, b_y - 6, &boost_str, color::WHITE, TRANSPARENT_BG);

    // 5. Bar gauges
    let bar_x = panel_x + 600;
    let bar_y = panel_y + 185;
    fb.draw_str(bar_x, bar_y, dash.temp, color::LIGHT_GRAY, TRANSPARENT_BG);
    fb.fill_rect(bar_x + 50, bar_y + 2, 80, 10, color::DARK_GRAY);
    let temp_w = if has_car { 50 } else { 10 };
    fb.fill_rect(bar_x + 50, bar_y + 2, temp_w, 10, theme_col);
    fb.draw_str(bar_x + 135, bar_y, "H", color::NOV_RED, TRANSPARENT_BG);

    fb.draw_str(bar_x, bar_y + 25, dash.fuel, color::LIGHT_GRAY, TRANSPARENT_BG);
    fb.fill_rect(bar_x + 50, bar_y + 27, 80, 10, color::DARK_GRAY);
    fb.fill_rect(bar_x + 50, bar_y + 27, 60, 10, color::NOV_GREEN);
    fb.draw_str(bar_x + 135, bar_y + 25, "F", color::NOV_GREEN, TRANSPARENT_BG);

    // 6. Warning lights
    let wl_y = panel_y + 235;
    let oil_active = !has_car;
    let oil_col = if oil_active { color::NOV_RED } else { 0x00_20_05_05 };
    fb.fill_rect(panel_x + 290, wl_y, 55, 20, oil_col);
    fb.draw_rect(panel_x + 290, wl_y, 55, 20, color::NOV_RED);
    fb.draw_str(panel_x + 295, wl_y + 3, dash.oil, if oil_active { color::WHITE } else { 0x00_55_11_11 }, oil_col);

    let batt_active = !has_car;
    let batt_col = if batt_active { color::NOV_RED } else { 0x00_20_05_05 };
    fb.fill_rect(panel_x + 360, wl_y, 55, 20, batt_col);
    fb.draw_rect(panel_x + 360, wl_y, 55, 20, color::NOV_RED);
    fb.draw_str(panel_x + 365, wl_y + 3, dash.batt, if batt_active { color::WHITE } else { 0x00_55_11_11 }, batt_col);

    let cel_active = !has_car || crate::obd::has_active_dtcs();
    let cel_col = if cel_active { color::NOV_YELLOW } else { 0x00_20_20_05 };
    fb.fill_rect(panel_x + 430, wl_y, 80, 20, cel_col);
    fb.draw_rect(panel_x + 430, wl_y, 80, 20, color::NOV_YELLOW);
    fb.draw_str(panel_x + 435, wl_y + 3, dash.cel, if cel_active { color::BLACK } else { 0x00_55_55_11 }, cel_col);
}

fn draw_gauge_face(fb: &crate::framebuffer::Framebuffer, cx: u32, cy: u32, r: u32, labels: &[&str], redline_idx: usize) {
    // Ring border
    crate::ndl::components::draw_circle_fb(fb, cx, cy, r, 0x00_33_33_33);

    // Ticks & Labels
    let steps = labels.len();
    for i in 0..steps {
        let angle = 225 - (i as i32 * 270 / (steps as i32 - 1));
        let is_red = i >= redline_idx;
        let col = if is_red { color::NOV_RED } else { color::LIGHT_GRAY };

        // Tick mark
        let len = r as i32 / 7;
        let (x1, y1) = crate::ndl::components::polar(cx, cy, r as i32 - len, angle);
        let (x2, y2) = crate::ndl::components::polar(cx, cy, r as i32 - 1, angle);
        crate::ndl::components::draw_line_fb(fb, x1, y1, x2, y2, col);

        // Label
        let l_rad = r as i32 - len - 10;
        let (lx, ly) = crate::ndl::components::polar(cx, cy, l_rad, angle);
        let text = labels[i];
        let tx = (lx - (text.len() as i32 * 4)).max(0) as u32;
        let ty = (ly - 6).max(0) as u32;
        fb.draw_str(tx, ty, text, if is_red { color::NOV_RED } else { color::WHITE }, TRANSPARENT_BG);
    }
}

fn draw_gauge_needle(fb: &crate::framebuffer::Framebuffer, cx: u32, cy: u32, len: u32, deg: i32, col: u32) {
    let (ex, ey) = crate::ndl::components::polar(cx, cy, len as i32, deg);
    crate::ndl::components::draw_line_fb(fb, cx as i32, cy as i32, ex, ey, col);
    crate::ndl::components::draw_line_fb(fb, cx as i32 + 1, cy as i32, ex, ey, col);
}

/// Render the Garage Tab Subview listing registered vehicles
fn draw_garage_view(panel_x: u32, panel_y: u32, panel_w: u32, panel_h: u32) {
    let fb = FB.lock();
    let theme_col = get_theme_color();

    fb.fill_rect(panel_x, panel_y, panel_w, panel_h, color::MID_GRAY);
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);

    let db = crate::nov::GARAGE.lock();
    let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
    let cnt = format!("{} VEHICLES REGISTERED", db.vehicles.len());
    fb.draw_str(panel_x + panel_w - 220, panel_y + 4, &cnt, color::BLACK, theme_col);

    if db.vehicles.is_empty() {
        fb.draw_str(panel_x + 30, panel_y + 60, "Your garage is completely empty.", color::LIGHT_GRAY, TRANSPARENT_BG);
        fb.draw_str(panel_x + 30, panel_y + 85, "To register your first car, type:", color::LIGHT_GRAY, TRANSPARENT_BG);
        fb.draw_str(panel_x + 30, panel_y + 110, "  garage add <year> <make> <model>", color::WHITE, TRANSPARENT_BG);
        return;
    }

    // Grid drawing: 2 columns, up to 6 vehicles
    for (i, car) in db.vehicles.iter().take(6).enumerate() {
        let is_col2 = i >= 3;
        let item_idx = if is_col2 { i - 3 } else { i };

        let card_x = panel_x + 15 + (if is_col2 { 375 } else { 0 });
        let card_y = panel_y + 36 + (item_idx as u32 * 78);
        let card_w = 350u32;
        let card_h = 70u32;

        let is_selected = selected_opt == Some(i + 1);
        let bg_col = if is_selected { 0x00_12_1B_15 } else { 0x00_15_15_20 };
        let border_col = if is_selected { color::NOV_GREEN } else { get_car_status_color(&car.status) };

        fb.fill_rect(card_x, card_y, card_w, card_h, bg_col);
        fb.draw_rect(card_x, card_y, card_w, card_h, border_col);

        // Badge number
        let badge = format!("{:02}", i + 1);
        fb.fill_rect(card_x + 10, card_y + 10, 48, 50, border_col);
        fb.draw_str(card_x + 22, card_y + 27, &badge, color::BLACK, border_col);

        // Details
        let title_text = format!("{} {} {}", car.year, car.make, car.model);
        fb.draw_str(card_x + 70, card_y + 12, &title_text, color::WHITE, TRANSPARENT_BG);
        
        let sub_text = format!("VIN: {}... | HP: {} | {}", &car.vin[..8.min(car.vin.len())], car.hp, car.status);
        fb.draw_str(card_x + 70, card_y + 30, &sub_text, border_col, TRANSPARENT_BG);

        let mileage_text = format!("Mileage: {} mi", car.mileage);
        fb.draw_str(card_x + 70, card_y + 48, &mileage_text, color::LIGHT_GRAY, TRANSPARENT_BG);

        if is_selected {
            fb.draw_str(card_x + card_w - 40, card_y + 27, "[OK]", color::NOV_GREEN, TRANSPARENT_BG);
            
            // Idle vibration (up and down 1 pixel based on CPU tick)
            let mut rdtsc: u64 = 0;
            unsafe { core::arch::asm!("rdtsc", out("eax") rdtsc, out("edx") _) };
            let is_running = false;
            let shake = if is_running { (rdtsc / 30_000_000) % 2 } else { 0 };

            // Draw Car Sprite Pixel Art!
            let sprite_x = card_x + card_w - 150; // moved slightly left
            let sprite_y = card_y + 20 + (shake as u32);
            for sy in 0..crate::assets::CAR_SPRITE_HEIGHT {
                for sx in 0..crate::assets::CAR_SPRITE_WIDTH {
                    let pixel_idx = sy * crate::assets::CAR_SPRITE_WIDTH + sx;
                    let color_code = crate::assets::CAR_SPRITE[pixel_idx];
                    if color_code != 0 {
                        let hex = match color_code {
                            1 => color::WHITE,
                            2 => 0x00_22_22_22, // Dark windows/tires
                            3 => 0x00_66_66_66, // Wheels
                            4 => color::NOV_RED,
                            5 => color::NOV_YELLOW,
                            _ => color::WHITE,
                        };
                        // Draw scale x2
                        let px = sprite_x + (sx as u32 * 2);
                        let py = sprite_y + (sy as u32 * 2);
                        fb.fill_rect(px, py, 2, 2, hex);
                    }
                }
            }
            
            // Draw Animated Exhaust Flame!
            if is_running {
                let flame_frame = (rdtsc / 40_000_000) % 3;
                let flame_x = sprite_x - 12; // Tailpipe area
                let flame_y = sprite_y + 24;
                if flame_frame == 0 {
                    fb.fill_rect(flame_x, flame_y, 10, 6, color::NOV_YELLOW);
                    fb.fill_rect(flame_x - 6, flame_y + 2, 6, 2, color::NOV_RED);
                } else if flame_frame == 1 {
                    fb.fill_rect(flame_x, flame_y - 2, 14, 8, color::NOV_ORANGE);
                    fb.fill_rect(flame_x - 8, flame_y + 2, 8, 4, color::NOV_YELLOW);
                } else {
                    fb.fill_rect(flame_x, flame_y - 1, 8, 4, color::NOV_RED);
                }
            }
        }
    }
}

fn handle_garage_clicks(mx: u32, my: u32, panel_x: u32, panel_y: u32) {
    let db = crate::nov::GARAGE.lock();
    for (i, _car) in db.vehicles.iter().take(6).enumerate() {
        let is_col2 = i >= 3;
        let item_idx = if is_col2 { i - 3 } else { i };

        let card_x = panel_x + 15 + (if is_col2 { 375 } else { 0 });
        let card_y = panel_y + 36 + (item_idx as u32 * 78);
        let card_w = 350u32;
        let card_h = 70u32;
        
        if mx >= card_x && mx <= card_x + card_w && my >= card_y && my <= card_y + card_h {
            *crate::nov::SELECTED_VEHICLE.lock() = Some(i + 1);
            // DO NOT PLAY PC SPEAKER "TOY" SOUND
            // *crate::speaker::music::IS_PLAYING.lock() = true;
            
            crate::sb16::play_pcm(crate::assets::GTR_IDLE_PCM);
            
            request_redraw();
            return;
        }
    }
}

/// Render the Diagnostics Tab Subview listing ECU and OBD-II lookup codes
fn draw_diagnostics_view(panel_x: u32, panel_y: u32, panel_w: u32, panel_h: u32) {
    let fb = FB.lock();
    let theme_col = get_theme_color();

    fb.fill_rect(panel_x, panel_y, panel_w, panel_h, color::MID_GRAY);
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);

    // Left Column: ECU Status List
    let col_w = (panel_w / 2) - 10;
    fb.draw_rect(panel_x + 8, panel_y + 8, col_w, panel_h - 16, theme_col);
    fb.fill_rect(panel_x + 9, panel_y + 9, col_w - 2, 20, theme_col);
    fb.draw_str(panel_x + 16, panel_y + 12, "ECU SENSORS & SYSTEM DIAGNOSTICS", color::BLACK, theme_col);

    let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
    let (obd_status, obd_color) = {
        let state = *crate::obd::OBD_STATE.lock();
        if state == crate::obd::ObdState::Connected {
            ("CONNECTED", color::NOV_GREEN)
        } else if selected_opt.is_some() {
            ("READY", color::NOV_YELLOW)
        } else {
            ("OFFLINE", color::NOV_ORANGE)
        }
    };

    let items = [
        ("Ignition Spark",     color::NOV_GREEN,  "ON"),
        ("Kernel Core",        color::NOV_GREEN,  "OK"),
        ("64-bit PAE Memory",  color::NOV_GREEN,  "OK"),
        ("Global Heap Size",   color::NOV_GREEN,  "OK"),
        ("VESA Framebuffer",   color::NOV_GREEN,  "OK"),
        ("Hardware Interrupts",color::NOV_GREEN,  "OK"),
        ("Garage Data Store",  color::NOV_GREEN,  "OK"),
        ("NOV AI Engine",      color::NOV_CYAN,   "ONLINE"),
        ("OBD-II Connection",  obd_color,         obd_status),
    ];

    for (i, (name, col, val)) in items.iter().enumerate() {
        let y = panel_y + 36 + (i as u32 * 24);
        fb.draw_str(panel_x + 16, y, name, color::LIGHT_GRAY, TRANSPARENT_BG);
        fb.fill_rect(panel_x + col_w - 90, y + 4, 8, 8, *col);
        fb.draw_str(panel_x + col_w - 74, y, val, *col, TRANSPARENT_BG);
    }

    // Right Column: Common OBD-II Reference Code database OR Active Diagnostics
    let col2_x = panel_x + (panel_w / 2) + 2;
    let is_connected = *crate::obd::OBD_STATE.lock() == crate::obd::ObdState::Connected;

    if is_connected {
        fb.draw_rect(col2_x, panel_y + 8, col_w, panel_h - 16, color::NOV_GREEN);
        fb.fill_rect(col2_x + 1, panel_y + 9, col_w - 2, 20, color::NOV_GREEN);
        fb.draw_str(col2_x + 8, panel_y + 12, "ACTIVE OBD-II ECU DIAGNOSTICS", color::BLACK, color::NOV_GREEN);

        // Print Connection Details
        fb.draw_str(col2_x + 12, panel_y + 40, "USB OBD-II Interface: CONNECTED", color::WHITE, TRANSPARENT_BG);
        fb.draw_str(col2_x + 12, panel_y + 56, "Device: ELM327 OBD-II Adapter", color::LIGHT_GRAY, TRANSPARENT_BG);
        fb.draw_str(col2_x + 12, panel_y + 72, "ECU Protocol: CAN ISO 15765-4", color::LIGHT_GRAY, TRANSPARENT_BG);

        // Divider
        fb.hline(col2_x + 8, panel_y + 94, col_w - 16, 0x00_1F_3A_1F);

        fb.draw_str(col2_x + 12, panel_y + 104, "ACTIVE TROUBLE CODES (DTCS):", color::NOV_YELLOW, TRANSPARENT_BG);

        let dtcs = crate::obd::ACTIVE_DTCS.lock();
        if dtcs.is_empty() {
            fb.draw_str(col2_x + 12, panel_y + 130, "No Active DTCs Stored (System OK)", color::NOV_GREEN, TRANSPARENT_BG);
            fb.draw_str(col2_x + 12, panel_y + 148, "Check Engine Light: OFF", color::LIGHT_GRAY, TRANSPARENT_BG);
        } else {
            for (i, code) in dtcs.iter().enumerate() {
                if i >= 4 { break; } // limit to avoid vertical overflow
                let y = panel_y + 130 + (i as u32 * 32);
                let desc = if let Some((d, _)) = crate::nov::diagnose_code(code) { d } else { "Unknown fault code" };
                fb.draw_str(col2_x + 12, y, &format!("- {}:", code), color::NOV_RED, TRANSPARENT_BG);
                fb.draw_str(col2_x + 12, y + 14, desc, color::WHITE, TRANSPARENT_BG);
            }
        }
    } else {
        fb.draw_rect(col2_x, panel_y + 8, col_w, panel_h - 16, color::NOV_YELLOW);
        fb.fill_rect(col2_x + 1, panel_y + 9, col_w - 2, 20, color::NOV_YELLOW);
        fb.draw_str(col2_x + 8, panel_y + 12, "COMMON OBD-II DIAGNOSTIC REFERENCE", color::BLACK, color::NOV_YELLOW);

        let codes = [
            ("P0101", "Mass Air Flow sensor circuit range issue."),
            ("P0171", "System Lean - Check for engine vacuum leaks."),
            ("P0300", "Random/Multiple cylinder misfire detected."),
            ("P0301", "Cylinder 1 Misfire - Swap plugs/coil packs."),
            ("P0420", "Catalyst converter efficiency below threshold."),
            ("P0500", "Vehicle Speed Sensor circuit failure."),
        ];

        for (i, (code, desc)) in codes.iter().enumerate() {
            let y = panel_y + 36 + (i as u32 * 36);
            fb.draw_str(col2_x + 10, y, code, color::NOV_YELLOW, TRANSPARENT_BG);
            fb.draw_str(col2_x + 10, y + 16, desc, color::WHITE, TRANSPARENT_BG);
        }
    }
}

/// Render the Tuning Tab Subview
fn draw_tuning_view(panel_x: u32, panel_y: u32, panel_w: u32, panel_h: u32) {
    let fb = FB.lock();
    let theme_col = get_theme_color();

    fb.fill_rect(panel_x, panel_y, panel_w, panel_h, color::MID_GRAY);
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);

    fb.fill_rect(panel_x, panel_y, panel_w, 24, theme_col);
    fb.draw_str(panel_x + 8, panel_y + 4, "ECU MAP & PERFORMANCE TUNING", color::BLACK, theme_col);

    let boost = *crate::obd::TARGET_BOOST_PSI.lock();
    let spark = *crate::obd::SPARK_ADVANCE.lock();

    // 1. Boost Pressure Controller
    let b_x = panel_x + 40;
    let b_y = panel_y + 60;
    fb.draw_str(b_x, b_y, "TARGET BOOST PRESSURE", color::LIGHT_GRAY, TRANSPARENT_BG);
    
    // [-] button
    fb.fill_rect(b_x, b_y + 20, 30, 30, 0x00_22_22_22);
    fb.draw_rect(b_x, b_y + 20, 30, 30, theme_col);
    fb.draw_str(b_x + 10, b_y + 26, "-", color::WHITE, TRANSPARENT_BG);

    // Value
    let boost_str = format!("{:02} PSI", boost);
    fb.fill_rect(b_x + 40, b_y + 20, 100, 30, 0x00_11_11_11);
    fb.draw_str(b_x + 60, b_y + 26, &boost_str, color::WHITE, TRANSPARENT_BG);

    // [+] button
    fb.fill_rect(b_x + 150, b_y + 20, 30, 30, 0x00_22_22_22);
    fb.draw_rect(b_x + 150, b_y + 20, 30, 30, theme_col);
    fb.draw_str(b_x + 160, b_y + 26, "+", color::WHITE, TRANSPARENT_BG);

    // 2. Ignition Timing Controller
    let s_x = panel_x + 40;
    let s_y = panel_y + 130;
    fb.draw_str(s_x, s_y, "SPARK ADVANCE (BTDC)", color::LIGHT_GRAY, TRANSPARENT_BG);

    // [-] button
    fb.fill_rect(s_x, s_y + 20, 30, 30, 0x00_22_22_22);
    fb.draw_rect(s_x, s_y + 20, 30, 30, theme_col);
    fb.draw_str(s_x + 10, s_y + 26, "-", color::WHITE, TRANSPARENT_BG);

    // Value
    let spark_str = format!("{:+02}°", spark);
    fb.fill_rect(s_x + 40, s_y + 20, 100, 30, 0x00_11_11_11);
    fb.draw_str(s_x + 65, s_y + 26, &spark_str, color::WHITE, TRANSPARENT_BG);

    // [+] button
    fb.fill_rect(s_x + 150, s_y + 20, 30, 30, 0x00_22_22_22);
    fb.draw_rect(s_x + 150, s_y + 20, 30, 30, theme_col);
    fb.draw_str(s_x + 160, s_y + 26, "+", color::WHITE, TRANSPARENT_BG);

    // 3. Flash ECU Button
    let f_x = panel_x + 40;
    let f_y = panel_y + 200;
    fb.fill_rect(f_x, f_y, 180, 40, color::NOV_RED);
    fb.draw_rect(f_x, f_y, 180, 40, color::WHITE);
    fb.draw_str(f_x + 30, f_y + 12, "FLASH ECU MAP", color::WHITE, color::NOV_RED);
    
    // Status text
    let (status, col) = {
        let state = *crate::obd::OBD_STATE.lock();
        if state == crate::obd::ObdState::Connected {
            ("ECU LINK ACTIVE - READY TO FLASH", color::NOV_GREEN)
        } else {
            ("WARNING: OBD-II DISCONNECTED", color::NOV_ORANGE)
        }
    };
    fb.draw_str(f_x + 200, f_y + 12, status, col, TRANSPARENT_BG);
}

fn handle_tuning_clicks(mx: u32, my: u32, panel_x: u32, panel_y: u32) {
    // Boost bounds
    let b_y = panel_y + 80;
    if my >= b_y && my <= b_y + 30 {
        if mx >= panel_x + 40 && mx <= panel_x + 70 {
            let mut b = crate::obd::TARGET_BOOST_PSI.lock();
            *b = (*b - 1).max(0);
            request_redraw();
        } else if mx >= panel_x + 190 && mx <= panel_x + 220 {
            let mut b = crate::obd::TARGET_BOOST_PSI.lock();
            *b = (*b + 1).min(45); // Max 45 PSI
            request_redraw();
        }
    }

    // Spark bounds
    let s_y = panel_y + 150;
    if my >= s_y && my <= s_y + 30 {
        if mx >= panel_x + 40 && mx <= panel_x + 70 {
            let mut s = crate::obd::SPARK_ADVANCE.lock();
            *s = (*s - 1).max(-10);
            request_redraw();
        } else if mx >= panel_x + 190 && mx <= panel_x + 220 {
            let mut s = crate::obd::SPARK_ADVANCE.lock();
            *s = (*s + 1).min(30);
            request_redraw();
        }
    }

    // Flash ECU bounds
    let f_y = panel_y + 200;
    if my >= f_y && my <= f_y + 40 {
        if mx >= panel_x + 40 && mx <= panel_x + 220 {
            crate::speaker::play_tone(1200, 50); // Flash beep
            crate::speaker::wait(50);
            crate::speaker::play_tone(1500, 100);
            request_redraw();
        }
    }
}

/// Render the Settings Tab Subview
fn draw_settings_view(panel_x: u32, panel_y: u32, panel_w: u32, panel_h: u32) {
    let fb = FB.lock();
    let theme_col = get_theme_color();

    fb.fill_rect(panel_x, panel_y, panel_w, panel_h, color::MID_GRAY);
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);

    fb.fill_rect(panel_x, panel_y, panel_w, 24, theme_col);
    fb.draw_str(panel_x + 8, panel_y + 4, "SYSTEM CONFIGURATION", color::BLACK, theme_col);

    // Left half: Settings Controls
    fb.draw_str(panel_x + 20, panel_y + 45, "CONTROLS & SHORTCUTS", theme_col, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 68, "  - [Tab Key]  : Cycle tabs in order", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 90, "  - Command    : garage select <num>", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 112, "  - Command    : nov ask \"<query>\"", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 134, "  - Command    : nov diagnose <OBD-II>", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 156, "  - Command    : theme <color>", color::WHITE, TRANSPARENT_BG);

    // Right half: Network Status telemetry
    let right_x = panel_x + 420;
    fb.draw_str(right_x, panel_y + 45, "NETWORK INTERFACE (eth0)", theme_col, TRANSPARENT_BG);
    
    let online = crate::net::DRIVER.lock().is_some();
    let status_str = if online { "ONLINE" } else { "OFFLINE" };
    let status_col = if online { color::NOV_GREEN } else { color::NOV_RED };
    
    fb.draw_str(right_x, panel_y + 68, "  - Status      :", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(right_x + 130, panel_y + 68, status_str, status_col, TRANSPARENT_BG);

    let mac = *crate::net::NET_MAC.lock();
    let mac_str = format!("{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}", mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]);
    fb.draw_str(right_x, panel_y + 90, "  - MAC Address :", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(right_x + 130, panel_y + 90, &mac_str, color::LIGHT_GRAY, TRANSPARENT_BG);

    let ip = *crate::net::NET_IP.lock();
    let ip_str = format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
    fb.draw_str(right_x, panel_y + 112, "  - IP Address  :", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(right_x + 130, panel_y + 112, &ip_str, color::LIGHT_GRAY, TRANSPARENT_BG);

    let tx_packets = crate::net::NET_STATS_TX.lock().packets;
    let rx_packets = crate::net::NET_STATS_RX.lock().packets;
    let stats_str = format!("TX: {} | RX: {}", tx_packets, rx_packets);
    fb.draw_str(right_x, panel_y + 134, "  - Telemetry   :", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(right_x + 130, panel_y + 134, &stats_str, color::WHITE, TRANSPARENT_BG);

    let theme_str = match *ACTIVE_THEME.lock() {
        ThemeColor::Cyan => "CYAN",
        ThemeColor::Orange => "ORANGE",
        ThemeColor::Red => "RED",
        ThemeColor::Green => "GREEN",
    };
    fb.draw_str(right_x, panel_y + 156, "  - System Theme:", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(right_x + 130, panel_y + 156, theme_str, theme_col, TRANSPARENT_BG);


    // Bottom banner: System specifications
    fb.fill_rect(panel_x + 20, panel_y + 195, panel_w - 40, 65, 0x00_12_0F_1A);
    fb.draw_rect(panel_x + 20, panel_y + 195, panel_w - 40, 65, theme_col);
    
    fb.draw_str(panel_x + 40, panel_y + 205, "OS: NovOS v0.1.0 (x86_64 bare-metal kernel)", color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 40, panel_y + 225, "MEM: 128MB allocated | 1MB Heap space initialized [BUMP ALLOCATOR]", color::LIGHT_GRAY, TRANSPARENT_BG);
    
    let active_str = match *ACTIVE_THEME.lock() {
        ThemeColor::Cyan => "CYAN (Default)",
        ThemeColor::Orange => "ORANGE",
        ThemeColor::Red => "RED (BEAST MODE)",
        ThemeColor::Green => "GREEN",
    };
    fb.draw_str(panel_x + 480, panel_y + 205, "ACTIVE THEME:", theme_col, TRANSPARENT_BG);
    fb.draw_str(panel_x + 590, panel_y + 205, active_str, color::WHITE, TRANSPARENT_BG);
    fb.draw_str(panel_x + 20, panel_y + 110, "> SET THEME RED", color::LIGHT_GRAY, color::MID_GRAY);
    fb.draw_str(panel_x + 20, panel_y + 130, "> SET THEME GREEN", color::LIGHT_GRAY, color::MID_GRAY);
}

/// Render the Files Tab Subview
fn draw_files_view(panel_x: u32, panel_y: u32, panel_w: u32, panel_h: u32) {
    use alloc::format;
    let fb = FB.lock();
    let theme_col = get_theme_color();

    fb.fill_rect(panel_x, panel_y, panel_w, panel_h, color::MID_GRAY);
    fb.draw_rect(panel_x, panel_y, panel_w, panel_h, theme_col);

    fb.fill_rect(panel_x, panel_y, panel_w, 24, theme_col);
    
    let current_path = crate::fs::CURRENT_PATH.lock().clone();
    let header_str = format!("FILE EXPLORER - {}", current_path);
    fb.draw_str(panel_x + 8, panel_y + 4, &header_str, color::BLACK, theme_col);

    // List directory contents
    if let Ok(list) = crate::fs::list_dir(&current_path) {
        let mut y = panel_y + 40;
        
        // Draw ".." if not root
        if current_path != "/" {
            fb.draw_str(panel_x + 20, y, "[DIR]  ..", color::NOV_ORANGE, color::MID_GRAY);
            y += 20;
        }

        for (name, is_dir) in list.iter() {
            let label = if *is_dir {
                format!("[DIR]  {}", name)
            } else {
                format!("[FILE] {}", name)
            };
            let c = if *is_dir { color::NOV_ORANGE } else { color::WHITE };
            fb.draw_str(panel_x + 20, y, &label, c, color::MID_GRAY);
            y += 20;
        }
    } else {
        fb.draw_str(panel_x + 20, panel_y + 40, "Error reading directory.", color::NOV_RED, color::MID_GRAY);
    }
}

fn handle_files_clicks(mx: u32, my: u32, panel_x: u32, panel_y: u32) {
    if mx < panel_x + 20 || mx > panel_x + 300 { return; }
    
    let mut current_path = crate::fs::CURRENT_PATH.lock().clone();
    
    if let Ok(list) = crate::fs::list_dir(&current_path) {
        let mut y = panel_y + 40;
        
        if current_path != "/" {
            if my >= y && my < y + 20 {
                // Clicked ".."
                let new_path = crate::fs::normalize_path(&current_path, "..");
                *crate::fs::CURRENT_PATH.lock() = new_path;
                request_redraw();
                return;
            }
            y += 20;
        }

        for (name, is_dir) in list.iter() {
            if my >= y && my < y + 20 {
                if *is_dir {
                    let new_path = crate::fs::normalize_path(&current_path, name);
                    *crate::fs::CURRENT_PATH.lock() = new_path;
                    request_redraw();
                } else {
                    // It's a file, maybe print it to serial or do nothing for now.
                    crate::serial::print("Clicked file: ");
                    crate::serial::print(name);
                    crate::serial::print("\n");
                }
                return;
            }
            y += 20;
        }
    }
}

fn get_car_status_color(status: &str) -> u32 {
    if status.contains("Stage") {
        color::NOV_YELLOW
    } else if status.contains("Turbo") {
        color::NOV_ORANGE
    } else if status.contains("Stock") {
        color::LIGHT_GRAY
    } else {
        color::NOV_CYAN
    }
}

fn draw_nov_panel() {
    let fb = FB.lock();
    let w = fb.width;
    let panel_x = 20u32;
    let panel_y = 370u32;
    let panel_w = w - 40;
    let panel_h = 160u32;
    drop(fb);

    SHELL.lock().draw(panel_x, panel_y, panel_w, panel_h);
}

fn draw_status_bar() {
    let fb = FB.lock();
    let w = fb.width;
    let h = fb.height;
    drop(fb);
    let fb = FB.lock();

    use alloc::format;
    let level_name = crate::ncl::current_level().name();
    let left  = &format!("NovOS v0.3  |  {}", level_name);
    let right = if crate::net::DRIVER.lock().is_some() { "ONLINE" } else { "OFFLINE" };
    crate::ndl::draw_statusbar(&fb, left, right);
}

// Transparent background sentinel
const TRANSPARENT_BG: u32 = 0xFF_FF_FF_FF;
