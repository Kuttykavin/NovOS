//! NovUI Dev Overlay — Ctrl+Alt+D
//!
//! Real-time performance and debug information.
//! Invaluable for performance work.
//!
//! Shows:
//!   Frame time    — how long last render took
//!   Widget count  — total widgets in last build
//!   View count    — total view nodes
//!   Layout time   — layout pass duration
//!   Render time   — render pass duration
//!   Window count  — registered WM windows
//!   Memory        — heap used/free
//!   Hovered widget — ID under cursor
//!   Focused widget — current focus
//!   Event queue   — pending events

use spin::Mutex;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::framebuffer::FB;
use alloc::format;

// ── Dev Stats ─────────────────────────────────────────────────────────────────

pub struct DevStats {
    pub enabled:       bool,
    pub frame_count:   u64,
    pub last_tick:     u64,

    // Counters updated each frame
    pub widget_count:  u32,
    pub view_count:    u32,
    pub window_count:  u32,
    pub event_pending: usize,

    // Timing (in timer ticks)
    pub layout_ticks:  u64,
    pub render_ticks:  u64,

    // Input state
    pub hovered_id:    u32,
    pub focused_id:    u32,
}

impl DevStats {
    pub const fn new() -> Self {
        DevStats {
            enabled:       false,
            frame_count:   0,
            last_tick:     0,
            widget_count:  0,
            view_count:    0,
            window_count:  0,
            event_pending: 0,
            layout_ticks:  0,
            render_ticks:  0,
            hovered_id:    0,
            focused_id:    0,
        }
    }
}

pub static STATS: Mutex<DevStats> = Mutex::new(DevStats::new());

// ── Toggle ────────────────────────────────────────────────────────────────────

pub fn toggle() {
    let mut s = STATS.lock();
    s.enabled = !s.enabled;
    let on = s.enabled;
    drop(s);
    crate::serial::print(if on { "DevOverlay: ON\n" } else { "DevOverlay: OFF\n" });
    crate::ui::request_redraw();
}

pub fn is_enabled() -> bool { STATS.lock().enabled }

// ── Update ────────────────────────────────────────────────────────────────────

pub fn update_frame() {
    let mut s = STATS.lock();
    s.frame_count   += 1;
    s.last_tick      = crate::timer::ticks();
    s.window_count   = crate::wm::WM.lock().window_count() as u32;
    s.event_pending  = crate::platform::events::BUS.lock().pending();
    s.widget_count   = 0; // updated by build pass (future)
    s.view_count     = 0; // updated by layout pass (future)
}

// ── Draw ──────────────────────────────────────────────────────────────────────

pub fn draw() {
    let s = STATS.lock();
    if !s.enabled { return; }
    drop(s);

    let fb = FB.lock();
    if !fb.ready { return; }

    let sw = fb.width;

    // Overlay panel — top right corner, compact
    let pw  = 220u32;
    let ph  = 220u32;
    let px  = sw - pw - spacing::SM;
    let py  = component::HEADER_H + spacing::SM;
    let acc = ndl::accent();

    // Background
    fb.fill_rect(px, py, pw, ph, 0x00_0A_0A_0F);
    fb.draw_rect(px, py, pw, ph, acc);

    // Header
    fb.fill_rect(px, py, pw, 20, 0x00_12_12_18);
    fb.hline(px, py + 20, pw, acc);
    fb.draw_str(px + spacing::XS, py + 2, "DEV OVERLAY", acc, 0x00_12_12_18);
    fb.draw_str(px + pw - 72, py + 2, "Ctrl+Alt+D", color::TEXT_TERTIARY, 0x00_12_12_18);

    let mut y = py + 24;
    let lx = px + spacing::SM;
    let vx = px + 120;

    let s = STATS.lock();

    let rows: &[(&str, alloc::string::String)] = &[
        ("Frame",    format!("{}", s.frame_count)),
        ("Windows",  format!("{}", s.window_count)),
        ("Events",   format!("{} pending", s.event_pending)),
        ("Widgets",  format!("{}", s.widget_count)),
        ("Views",    format!("{}", s.view_count)),
    ];

    for (key, val) in rows {
        fb.draw_str(lx, y, key, color::TEXT_SECONDARY, color::TRANSPARENT);
        fb.draw_str(vx, y, val, color::TEXT_PRIMARY, color::TRANSPARENT);
        y += 16;
    }

    y += 4;
    fb.hline(lx, y, pw - spacing::SM * 2, color::BORDER_SUBTLE);
    y += 6;

    // Memory
    let used_kb  = crate::ik::memory::heap_used() / 1024;
    let total_kb = crate::ik::memory::HEAP_SIZE / 1024;
    let pct      = (used_kb * 100 / total_kb.max(1)) as u32;
    fb.draw_str(lx, y, "Heap", color::TEXT_SECONDARY, color::TRANSPARENT);
    fb.draw_str(vx, y, &format!("{}KB / {}KB", used_kb, total_kb), color::TEXT_PRIMARY, color::TRANSPARENT);
    y += 16;

    // Memory bar
    let bar_w = pw - spacing::SM * 2;
    fb.fill_rect(lx, y, bar_w, 6, color::GAUGE_TRACK);
    let fill = (bar_w * pct.min(100)) / 100;
    let bar_col = if pct > 80 { color::GAUGE_REDLINE } else { acc };
    if fill > 0 { fb.fill_rect(lx, y, fill, 6, bar_col); }
    y += 12;

    fb.hline(lx, y, pw - spacing::SM * 2, color::BORDER_SUBTLE);
    y += 6;

    // Accent
    fb.draw_str(lx, y, "Accent", color::TEXT_SECONDARY, color::TRANSPARENT);
    let acc_name = crate::ndl::ACCENT.lock().name();
    fb.fill_rect(vx, y + 2, 10, 10, acc);
    fb.draw_str(vx + 14, y, acc_name, color::TEXT_PRIMARY, color::TRANSPARENT);
    y += 16;

    // NDL + NovUI version
    fb.draw_str(lx, y, "NDL", color::TEXT_SECONDARY, color::TRANSPARENT);
    fb.draw_str(vx, y, crate::ndl::principles::version(), color::TEXT_PRIMARY, color::TRANSPARENT);
    y += 16;

    fb.draw_str(lx, y, "NovUI", color::TEXT_SECONDARY, color::TRANSPARENT);
    fb.draw_str(vx, y, "1.0.0", color::TEXT_PRIMARY, color::TRANSPARENT);
    y += 16;

    // ALE level
    fb.draw_str(lx, y, "ALE Level", color::TEXT_SECONDARY, color::TRANSPARENT);
    fb.draw_str(vx, y, crate::ncl::current_level().name(), acc, color::TRANSPARENT);
}
