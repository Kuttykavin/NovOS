//! NovOS First-Party Applications
//!
//! All applications built exclusively with NDL 1.0 + NovUI.
//! No raw framebuffer calls. All text through NCL/ALE.

pub mod explorer;
pub mod settings;
pub mod terminal;
pub mod monitor;
pub mod sandbox;
pub mod garage;
pub mod showcase;

pub fn draw_all() {
    explorer::draw();
    settings::draw();
    terminal::draw();
    monitor::draw();
    sandbox::draw();
    garage::draw();
    showcase::draw();
    // Dev Overlay — always on top of everything
    crate::novui::devoverlay::draw();
    // Global Search palette (Now Nova)
    crate::ui::nova::draw();
    // Notification toasts + center
    crate::platform::notify::draw_center();
    crate::platform::notify::draw_toast();
}

pub fn handle_click(mx: u32, my: u32) {
    explorer::handle_click(mx, my);
    settings::handle_click(mx, my);
    terminal::handle_click(mx, my);
    monitor::handle_click(mx, my);
    sandbox::handle_click(mx, my);
    garage::handle_click(mx, my);
    showcase::handle_click(mx, my);
    
    // Fallback to legacy dashboard UI (tabs, garage, tuning, etc.)
    crate::ui::handle_mouse_click();
}

pub fn handle_key(c: u8) {
    // Search consumes all keys when open
    if crate::ui::nova::is_open() {
        crate::ui::nova::handle_key(c);
        return;
    }
    if explorer::is_visible() {
        explorer::EXPLORER.lock().handle_key(c);
    }
    if settings::is_visible() {
        settings::SETTINGS.lock().handle_key(c);
    }
    if terminal::is_visible() {
        terminal::handle_key(c);
    }
    if garage::is_visible() {
        garage::handle_key(c);
    }
}
