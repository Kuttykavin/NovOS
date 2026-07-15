use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::ncl::NotifPriority;
use crate::framebuffer::FB;

#[derive(Clone, PartialEq)]
pub enum NotifAction {
    Dismiss,
    OpenApp(&'static str),
    RunCommand(&'static str),
}

#[derive(Clone)]
pub struct HistoryEntry {
    pub message:  String,
    pub priority: NotifPriority,
    pub action:   Option<(String, NotifAction)>, // Label, Action
    pub tick:     u64,
}

pub struct NotifCenter {
    pub open:    bool,
    pub history: Vec<HistoryEntry>,
    // Active toast (shown briefly, then fades)
    pub toast:       Option<HistoryEntry>,
    pub toast_tick:  u64,
    pub toast_ttl:   u64, // ticks to show
}

impl NotifCenter {
    pub const fn new() -> Self {
        NotifCenter {
            open:      false,
            history:   Vec::new(),
            toast:     None,
            toast_tick: 0,
            toast_ttl:  0,
        }
    }

    pub fn push(&mut self, msg: &str, priority: NotifPriority, action: Option<(String, NotifAction)>) {
        let entry = HistoryEntry {
            message:  String::from(msg),
            priority,
            action,
            tick:     crate::timer::ticks(),
        };
        self.toast      = Some(entry.clone());
        self.toast_tick = crate::timer::ticks();
        self.toast_ttl  = 300; // ~3 seconds at 100Hz
        self.history.push(entry);
        
        // Keep last 50
        if self.history.len() > 50 {
            self.history.remove(0);
        }
    }

    pub fn tick_toast(&mut self) {
        if self.toast.is_some() {
            if crate::timer::ticks().wrapping_sub(self.toast_tick) > self.toast_ttl {
                self.toast = None;
                crate::ui::request_redraw();
            }
        }
    }
}

pub static CENTER: Mutex<NotifCenter> = Mutex::new(NotifCenter::new());

pub fn post(msg: &str, priority: NotifPriority) {
    CENTER.lock().push(msg, priority, None);
    crate::ui::request_redraw();
}

pub fn post_with_action(msg: &str, priority: NotifPriority, action_label: &str, action: NotifAction) {
    CENTER.lock().push(msg, priority, Some((String::from(action_label), action)));
    crate::ui::request_redraw();
}

pub fn tick() {
    CENTER.lock().tick_toast();
}

pub fn is_open() -> bool {
    CENTER.lock().open
}

pub fn toggle() {
    let mut c = CENTER.lock();
    c.open = !c.open;
    crate::ui::request_redraw();
}

pub fn draw_toast() {
    let c = CENTER.lock();
    let toast = match &c.toast { Some(t) => t.clone(), None => return };
    drop(c);

    let fb = FB.lock();
    if !fb.ready { return; }
    
    // Draw toast at top right
    let pw = 300u32;
    let ph = if toast.action.is_some() { 90u32 } else { 60u32 };
    let px = fb.width - pw - spacing::LG;
    let py = spacing::LG;

    let border = match toast.priority {
        NotifPriority::Info     => color::SUCCESS, // Default to Success/Info
        NotifPriority::Warning  => color::WARNING,
        NotifPriority::Critical => color::DANGER,
    };

    fb.fill_rect(px, py, pw, ph, color::SURFACE_2);
    fb.fill_rect(px, py, 4, ph, border); // left border accent
    
    typography::body(&fb, px + spacing::MD, py + spacing::MD, &toast.message, color::TEXT_PRIMARY);

    if let Some((label, _)) = toast.action {
        // Draw action button
        let btn_y = py + spacing::MD + TypeRole::Body.line_height() + spacing::SM;
        fb.fill_rect(px + spacing::MD, btn_y, pw - spacing::MD * 2, 24, color::SURFACE_3);
        typography::caption(&fb, px + spacing::LG, btn_y + 4, &label);
    }
}

pub fn draw_center() {
    let c = CENTER.lock();
    if !c.open { return; }

    let fb = FB.lock();
    if !fb.ready { return; }

    let sw = fb.width;
    let pw = 320u32;
    let ph = 400u32;
    let px = sw - pw;
    let py = component::HEADER_H + 1;
    let acc = ndl::accent();

    crate::ndl::draw_panel(&fb, px, py, pw, ph, color::SURFACE_2, acc);
    fb.fill_rect(px, py, pw, component::TITLEBAR_H, color::SURFACE_3);
    fb.hline(px, py + component::TITLEBAR_H, pw, acc);
    typography::body(&fb, px + spacing::MD,
        py + (component::TITLEBAR_H - TypeRole::Body.char_height()) / 2,
        "Notifications", acc);

    let history = c.history.clone();
    drop(c);

    let row_h = TypeRole::Body.line_height() + TypeRole::Caption.line_height() + spacing::SM;
    let mut ry = py + component::TITLEBAR_H + spacing::SM;

    if history.is_empty() {
        typography::caption(&fb, px + spacing::MD, ry + spacing::LG,
            "No notifications.");
        return;
    }

    for entry in history.iter().rev().take(8) {
        let border = match entry.priority {
            NotifPriority::Info     => color::SUCCESS,
            NotifPriority::Warning  => color::WARNING,
            NotifPriority::Critical => color::DANGER,
        };
        
        let item_h = if entry.action.is_some() { row_h + 30 } else { row_h };

        fb.fill_rect(px + spacing::XS, ry, pw - spacing::XS * 2, item_h, color::SURFACE_1);
        fb.fill_rect(px + spacing::XS, ry, 3, item_h, border);
        typography::body(&fb, px + spacing::MD, ry + spacing::XS,
            &entry.message, color::TEXT_PRIMARY);
            
        let age = crate::timer::ticks().wrapping_sub(entry.tick) / 100;
        let age_str = alloc::format!("{}s ago", age);
        typography::caption(&fb, px + spacing::MD,
            ry + TypeRole::Body.line_height() + spacing::XS, &age_str);

        if let Some((label, _)) = &entry.action {
            let btn_y = ry + TypeRole::Body.line_height() + TypeRole::Caption.line_height() + spacing::SM;
            fb.fill_rect(px + spacing::MD, btn_y, pw - spacing::MD * 2, 20, color::SURFACE_3);
            typography::caption(&fb, px + spacing::LG, btn_y + 2, label);
        }

        ry += item_h + spacing::XS;
    }
}
