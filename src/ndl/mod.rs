//! NovOS Design Language (NDL) — Version 1.0
//!
//! The design constitution of NovOS.
//!
//! ┌─────────────────────────────────────────────┐
//! │              NovOS Design Language           │
//! │                                             │
//! │  ┌─────────┐  ┌──────────┐  ┌───────────┐  │
//! │  │  Color  │  │ Motion   │  │   Sound   │  │
//! │  │ Engine  │  │ Engine   │  │  Engine   │  │
//! │  └─────────┘  └──────────┘  └───────────┘  │
//! │  ┌─────────┐  ┌──────────┐  ┌───────────┐  │
//! │  │  Type   │  │Component │  │ Inspector │  │
//! │  │ System  │  │ Library  │  │ Ctrl+Sh+I │  │
//! │  └─────────┘  └──────────┘  └───────────┘  │
//! │  ┌──────────────────────────────────────┐   │
//! │  │    Automotive Language Engine (ALE)  │   │
//! │  │          (see ncl/mod.rs)            │   │
//! │  └──────────────────────────────────────┘   │
//! └─────────────────────────────────────────────┘
//!
//! NDL Principles (see principles.rs for full detail):
//!   1. Clarity before decoration
//!   2. Motion should communicate, never distract
//!   3. Whitespace is luxury
//!   4. Every pixel has a purpose
//!   5. Automotive inspiration, not imitation
//!   6. Never sacrifice usability for style
//!   7. The OS should disappear behind the user's work
//!   8. One language. Every surface.
//!   9. Premium is earned through details
//!  10. Build for the long run
//!
//! Usage from application code:
//!   use crate::ndl;
//!   use crate::ndl::{color, spacing, component};
//!   use crate::ndl::components;
//!   use crate::ndl::typography;
//!   use crate::ndl::motion;
//!   use crate::ndl::sound;

// ── Sub-engines ───────────────────────────────────────────────────────────────
pub mod principles;
pub mod motion;
pub mod sound;
pub mod typography;
pub mod components;
pub mod inspector;

// M15 (NovUI 2.0) Engines
pub mod theme;
pub mod tokens;
pub mod grid;
pub mod elevation;

// ── Legacy Constants (To be migrated in Phase 4) ──────────────────────────────
pub use color_engine as color;
pub mod color_engine {
    // ── Surfaces ─────────────────────────────────────────────────────────────
    pub const VOID:           u32 = 0x00_07_07_09;
    pub const SURFACE_0:      u32 = 0x00_0D_0D_10;
    pub const SURFACE_1:      u32 = 0x00_14_14_18;
    pub const SURFACE_2:      u32 = 0x00_1C_1C_22;
    pub const SURFACE_3:      u32 = 0x00_24_24_2C;

    // ── Borders ───────────────────────────────────────────────────────────────
    pub const BORDER_SUBTLE:  u32 = 0x00_20_20_28;
    pub const BORDER_MID:     u32 = 0x00_30_30_3C;
    pub const BORDER_STRONG:  u32 = 0x00_44_44_55;

    // ── Text ──────────────────────────────────────────────────────────────────
    pub const TEXT_PRIMARY:   u32 = 0x00_EE_EE_F0;
    pub const TEXT_SECONDARY: u32 = 0x00_88_88_98;
    pub const TEXT_TERTIARY:  u32 = 0x00_50_50_60;
    pub const TEXT_INVERSE:   u32 = 0x00_07_07_09;

    // ── Accents ───────────────────────────────────────────────────────────────
    pub const ACCENT_BLUE:    u32 = 0x00_FF_88_00; // Electric Blue (BGR)
    pub const ACCENT_RED:     u32 = 0x00_22_22_CC; // Performance Red (BGR)
    pub const ACCENT_YELLOW:  u32 = 0x00_00_CC_FF; // AMG Yellow (BGR)
    pub const ACCENT_ORANGE:  u32 = 0x00_00_77_FF; // McLaren Orange (BGR)
    pub const ACCENT_GREEN:   u32 = 0x00_44_AA_00; // British Racing Green (BGR)
    pub const ACCENT_WHITE:   u32 = 0x00_DD_DD_DD; // Platinum White (BGR)

    // ── Semantic ──────────────────────────────────────────────────────────────
    pub const SUCCESS:        u32 = 0x00_55_CC_00;
    pub const WARNING:        u32 = 0x00_00_AA_FF;
    pub const DANGER:         u32 = 0x00_33_33_CC;
    pub const INFO:           u32 = 0x00_FF_AA_00;

    // ── Gauge / Instrument ────────────────────────────────────────────────────
    pub const GAUGE_TRACK:    u32 = 0x00_1A_1A_22;
    pub const GAUGE_FILL:     u32 = 0x00_FF_88_00;
    pub const GAUGE_REDLINE:  u32 = 0x00_33_33_CC;
    pub const GAUGE_TICK:     u32 = 0x00_55_55_66;
    pub const GAUGE_LABEL:    u32 = 0x00_88_88_98;

    // ── Meta ──────────────────────────────────────────────────────────────────
    pub const TRANSPARENT:    u32 = 0xFF_FF_FF_FF;
}

pub mod spacing {
    pub const XS:  u32 = 4;
    pub const SM:  u32 = 8;
    pub const MD:  u32 = 16;
    pub const LG:  u32 = 24;
    pub const XL:  u32 = 40;
    pub const XXL: u32 = 64;
}

pub mod type_scale {
    pub const BODY_W:      u32 = 8;
    pub const BODY_H:      u32 = 16;
    pub const LABEL_W:     u32 = 8;
    pub const LABEL_H:     u32 = 16;
    pub const SUBTITLE_W:  u32 = 16;
    pub const SUBTITLE_H:  u32 = 32;
    pub const SUBTITLE_SCALE: u32 = 2;
    pub const TITLE_W:     u32 = 24;
    pub const TITLE_H:     u32 = 48;
    pub const TITLE_SCALE: u32 = 3;
    pub const HERO_W:      u32 = 32;
    pub const HERO_H:      u32 = 64;
    pub const HERO_SCALE:  u32 = 4;
    pub const GAUGE_W:     u32 = 16;
    pub const GAUGE_H:     u32 = 32;
}

pub mod radius {
    pub const SM:  u32 = 4;
    pub const MD:  u32 = 8;
    pub const LG:  u32 = 12;
    pub const XL:  u32 = 16;
}

pub mod component {
    use super::spacing;
    pub const TASKBAR_H:       u32 = 44;
    pub const TITLEBAR_H:      u32 = 36;
    pub const WINDOW_PADDING:  u32 = spacing::MD;
    pub const HEADER_H:        u32 = 48;
    pub const HEADER_PADDING:  u32 = spacing::MD;
    pub const SIDEBAR_W:       u32 = 220;
    pub const CARD_PADDING:    u32 = spacing::LG;
    pub const BTN_H:           u32 = 36;
    pub const BTN_RADIUS:      u32 = super::radius::SM;
    pub const INPUT_H:         u32 = 36;
    pub const NOTIF_W:         u32 = 340;
    pub const NOTIF_H:         u32 = 64;
    pub const STATUSBAR_H:     u32 = 28;
    pub const GAUGE_LG_R:      u32 = 90;
    pub const GAUGE_MD_R:      u32 = 55;
    pub const GAUGE_SM_R:      u32 = 35;
}

// ── Accent Color System ───────────────────────────────────────────────────────

use spin::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AccentColor {
    Blue,
    Red,
    Yellow,
    Orange,
    Green,
    White,
}

impl AccentColor {
    pub fn value(&self) -> u32 {
        match self {
            AccentColor::Blue   => color::ACCENT_BLUE,
            AccentColor::Red    => color::ACCENT_RED,
            AccentColor::Yellow => color::ACCENT_YELLOW,
            AccentColor::Orange => color::ACCENT_ORANGE,
            AccentColor::Green  => color::ACCENT_GREEN,
            AccentColor::White  => color::ACCENT_WHITE,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            AccentColor::Blue   => "Electric Blue",
            AccentColor::Red    => "Performance Red",
            AccentColor::Yellow => "AMG Yellow",
            AccentColor::Orange => "McLaren Orange",
            AccentColor::Green  => "British Racing Green",
            AccentColor::White  => "Platinum White",
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "blue"   | "electric blue"         => Some(AccentColor::Blue),
            "red"    | "performance red"       => Some(AccentColor::Red),
            "yellow" | "amg yellow"            => Some(AccentColor::Yellow),
            "orange" | "mclaren orange"        => Some(AccentColor::Orange),
            "green"  | "british racing green"  => Some(AccentColor::Green),
            "white"  | "platinum white"        => Some(AccentColor::White),
            _ => None,
        }
    }
}

pub static ACCENT: Mutex<AccentColor> = Mutex::new(AccentColor::Blue);

/// Get the current accent color value (BGR u32)
pub fn accent() -> u32 {
    ACCENT.lock().value()
}

pub fn set_accent(a: AccentColor) {
    *ACCENT.lock() = a;
    let _ = crate::fs::write_file("/config/accent.txt", a.name().as_bytes().to_vec());
    crate::serial::print("NDL: accent=");
    crate::serial::print(a.name());
    crate::serial::print("\n");
}

pub fn load_accent() {
    if let Ok(bytes) = crate::fs::read_file("/config/accent.txt") {
        if let Ok(s) = core::str::from_utf8(&bytes) {
            if let Some(a) = AccentColor::from_name(s) {
                *ACCENT.lock() = a;
            }
        }
    }
}

// ── NDL Drawing API ───────────────────────────────────────────────────────────
// High-level drawing functions used across the entire OS.

use crate::framebuffer::Framebuffer;

pub fn draw_desktop_bg(fb: &Framebuffer) {
    fb.clear(color::VOID);
    // Ultra-subtle 40px grid — barely visible, premium texture
    for y in (0..fb.height).step_by(40) {
        fb.hline(0, y, fb.width, color::SURFACE_0);
    }
    for x in (0..fb.width).step_by(40) {
        fb.vline(x, 0, fb.height, color::SURFACE_0);
    }
}

pub fn draw_header(fb: &Framebuffer, title: &str, right_text: &str) {
    let w = fb.width;
    let acc = accent();
    fb.fill_rect(0, 0, w, component::HEADER_H, color::SURFACE_1);
    fb.hline(0, component::HEADER_H, w, acc);
    typography::body(fb, spacing::MD, (component::HEADER_H - 16) / 2, title, color::TEXT_PRIMARY);
    if !right_text.is_empty() {
        let rx = w.saturating_sub(right_text.len() as u32 * 8 + spacing::MD);
        typography::body(fb, rx, (component::HEADER_H - 16) / 2, right_text, color::TEXT_SECONDARY);
    }
}

pub fn draw_statusbar(fb: &Framebuffer, left: &str, right: &str) {
    let w = fb.width;
    let h = fb.height;
    let bar_y = h - component::STATUSBAR_H;
    fb.fill_rect(0, bar_y, w, component::STATUSBAR_H, color::SURFACE_0);
    fb.hline(0, bar_y, w, color::BORDER_SUBTLE);
    typography::caption(fb, spacing::MD, bar_y + (component::STATUSBAR_H - 16) / 2, left);
    if !right.is_empty() {
        let rx = w.saturating_sub(right.len() as u32 * 8 + spacing::MD);
        typography::caption(fb, rx, bar_y + (component::STATUSBAR_H - 16) / 2, right);
    }
}

pub fn draw_notification(fb: &Framebuffer, msg: &str, priority: crate::ncl::NotifPriority) {
    let w = fb.width;
    let nx = w - component::NOTIF_W - spacing::LG;
    let ny = component::HEADER_H + spacing::MD;
    components::toast(fb, nx, ny, msg, priority);
}

pub fn draw_panel(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, bg: u32, border: u32) {
    fb.fill_rect(x, y, w, h, bg);
    if border != color::TRANSPARENT {
        fb.draw_rect(x, y, w, h, border);
    }
    // Soften corners
    if w > 4 && h > 4 {
        for c in 0..2u32 {
            if x + c < fb.width && y + c < fb.height {
                fb.put_pixel(x + c, y + c, bg);
                fb.put_pixel(x + w - 1 - c, y + c, bg);
                fb.put_pixel(x + c, y + h - 1 - c, bg);
                fb.put_pixel(x + w - 1 - c, y + h - 1 - c, bg);
            }
        }
    }
}

pub fn draw_window(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, title: &str) {
    let win = components::Window { x, y, w, h, title: unsafe { core::mem::transmute(title) } };
    win.draw(fb, &components::Context::normal());
}

pub fn draw_button(fb: &Framebuffer, x: u32, y: u32, w: u32, label: &str, primary: bool) {
    let ctx = components::Context::normal();
    if primary {
        components::button(fb, x, y, w, label, &ctx);
    } else {
        components::button_secondary(fb, x, y, w, label, &ctx);
    }
}

pub fn draw_bar(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, pct: u32, danger_at: u32) {
    components::progress_bar(fb, x, y, w, h, pct, danger_at);
}

pub fn draw_status(fb: &Framebuffer, x: u32, y: u32, label: &str, ok: bool) {
    components::status_dot(fb, x, y, label, ok);
}

pub fn draw_label(fb: &Framebuffer, x: u32, y: u32, key: &str, value: &str, value_color: u32) {
    components::label_value(fb, x, y, key, value, value_color);
}

pub fn draw_card(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, selected: bool) {
    components::card(fb, x, y, w, h, selected);
}

/// 2× scaled text (heading weight)
pub fn draw_text_2x(fb: &Framebuffer, x: u32, y: u32, s: &str, col: u32) {
    typography::heading(fb, x, y, s, col);
}

/// 3× scaled text (display weight)
pub fn draw_text_3x(fb: &Framebuffer, x: u32, y: u32, s: &str, col: u32) {
    typography::display_l(fb, x, y, s, col);
}

// ── Init ──────────────────────────────────────────────────────────────────────

pub fn init() {
    load_accent();
    sound::init();
    crate::serial::print("NDL: NovOS Design Language 1.0 initialized\n");
    crate::serial::print("NDL: accent=");
    crate::serial::print(ACCENT.lock().name());
    crate::serial::print("\n");
}
