//! NDL Component Library
//!
//! This is the visual vocabulary of NovOS.
//! Every application — built-in or third-party — builds its UI
//! from these components. This guarantees visual consistency
//! across the entire operating system.
//!
//! Using these components means:
//!   - Your app automatically respects the user's accent color
//!   - Your app automatically respects NDL spacing
//!   - Your app looks and feels like NovOS, not a random app
//!   - Motion and sound are handled for you
//!
//! Component catalog:
//!   Window        — floating application window
//!   Panel         — content area within a window
//!   Card          — content container, selectable
//!   Button        — primary and secondary actions
//!   IconButton    — icon-only action
//!   Label         — key/value display
//!   Divider       — horizontal section separator
//!   Badge         — small status indicator (number/dot)
//!   ProgressBar   — linear progress / gauge bar
//!   Gauge         — circular instrument gauge
//!   StatusDot     — colored status indicator
//!   Toast         — notification overlay
//!   SearchBar     — input with search icon
//!   Tabs          — horizontal navigation tabs
//!   Sidebar       — vertical navigation panel
//!   ListItem      — row in a list
//!   Dropdown      — selection overlay
//!   Slider        — value range control
//!   Toggle        — on/off switch
//!   Chip          — small tag/label
//!   Separator     — thin rule between sections

use crate::framebuffer::Framebuffer;
use super::{color, spacing, component, radius};
use super::typography::{self, TypeRole};

// ── NDL Context ───────────────────────────────────────────────────────────────
//
// Every component receives context for rendering.
// Context carries: accent color, current state, enabled/disabled.

pub struct Context {
    pub accent:   u32,
    pub enabled:  bool,
    pub focused:  bool,
    pub hovered:  bool,
    pub pressed:  bool,
}

impl Context {
    pub fn normal() -> Self {
        Context {
            accent:  super::accent(),
            enabled: true,
            focused: false,
            hovered: false,
            pressed: false,
        }
    }

    pub fn focused() -> Self {
        let mut c = Self::normal();
        c.focused = true;
        c
    }

    pub fn disabled() -> Self {
        Context {
            accent:  color::TEXT_TERTIARY,
            enabled: false,
            focused: false,
            hovered: false,
            pressed: false,
        }
    }
}

// ── Helper: rounded rect ──────────────────────────────────────────────────────

fn draw_rounded_rect(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, bg: u32, border: u32, r: u32) {
    fb.fill_rect(x, y, w, h, bg);
    if border != color::TRANSPARENT {
        fb.draw_rect(x, y, w, h, border);
    }
    // Soften corners by 2px
    let r = r.min(w / 2).min(h / 2);
    if r >= 2 {
        for corner_offset in 0..r.min(3) {
            let inset = r - corner_offset;
            // Erase corners to create rounded feel
            if x + inset < fb.width && y + inset < fb.height {
                fb.put_pixel(x + corner_offset, y + corner_offset, bg);
            }
            if x + w > inset && y + inset < fb.height {
                fb.put_pixel(x + w - 1 - corner_offset, y + corner_offset, bg);
            }
            if x + inset < fb.width && y + h > inset {
                fb.put_pixel(x + corner_offset, y + h - 1 - corner_offset, bg);
            }
            if x + w > inset && y + h > inset {
                fb.put_pixel(x + w - 1 - corner_offset, y + h - 1 - corner_offset, bg);
            }
        }
    }
}

// ── Window ────────────────────────────────────────────────────────────────────

pub struct Window {
    pub x: u32, pub y: u32,
    pub w: u32, pub h: u32,
    pub title: &'static str,
}

impl Window {
    pub fn draw(&self, fb: &Framebuffer, ctx: &Context) {
        let border = if ctx.focused { ctx.accent } else { color::BORDER_MID };

        // Window background
        draw_rounded_rect(fb, self.x, self.y, self.w, self.h,
            color::SURFACE_1, border, radius::LG);

        // Title bar
        fb.fill_rect(self.x, self.y, self.w, component::TITLEBAR_H, color::SURFACE_3);
        fb.hline(self.x, self.y + component::TITLEBAR_H, self.w, ctx.accent);

        // Title text
        let ty = self.y + (component::TITLEBAR_H - TypeRole::Body.char_height()) / 2;
        typography::body(fb, self.x + spacing::MD, ty, self.title, color::TEXT_PRIMARY);

        // Window controls — three dots (close/min/max), right aligned
        let dot_y = self.y + component::TITLEBAR_H / 2 - 3;
        let base_x = self.x + self.w - spacing::MD - 8;
        // Close dot — accent
        fb.fill_rect(base_x,      dot_y, 7, 7, ctx.accent);
        // Min dot — border
        fb.fill_rect(base_x - 16, dot_y, 7, 7, color::BORDER_STRONG);
        // Max dot — border
        fb.fill_rect(base_x - 32, dot_y, 7, 7, color::BORDER_STRONG);
    }

    /// Content area (below title bar)
    pub fn content_y(&self) -> u32 { self.y + component::TITLEBAR_H + 1 }
    pub fn content_h(&self) -> u32 { self.h.saturating_sub(component::TITLEBAR_H + 1) }
}

// ── Panel ─────────────────────────────────────────────────────────────────────

pub fn panel(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32) {
    draw_rounded_rect(fb, x, y, w, h, color::SURFACE_1, color::BORDER_SUBTLE, radius::MD);
}

// ── Card ──────────────────────────────────────────────────────────────────────

pub fn card(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32, selected: bool) {
    let acc = super::accent();
    let bg     = if selected { color::SURFACE_2 } else { color::SURFACE_1 };
    let border = if selected { acc } else { color::BORDER_SUBTLE };
    draw_rounded_rect(fb, x, y, w, h, bg, border, radius::MD);
    if selected {
        // Accent selection strip — left side, 3px
        fb.fill_rect(x + 1, y + radius::SM, 3, h - radius::SM * 2, acc);
    }
}

// ── Button ────────────────────────────────────────────────────────────────────

pub fn button(fb: &Framebuffer, x: u32, y: u32, w: u32, label: &str, ctx: &Context) {
    let (bg, fg, border) = if !ctx.enabled {
        (color::SURFACE_1, color::TEXT_TERTIARY, color::BORDER_SUBTLE)
    } else if ctx.pressed {
        (color::SURFACE_3, ctx.accent, ctx.accent)
    } else {
        (ctx.accent, color::TEXT_INVERSE, ctx.accent)
    };
    draw_rounded_rect(fb, x, y, w, component::BTN_H, bg, border, radius::SM);
    let tx = x + (w.saturating_sub(label.len() as u32 * TypeRole::Body.char_width())) / 2;
    let ty = y + (component::BTN_H - TypeRole::Body.char_height()) / 2;
    typography::body(fb, tx, ty, label, fg);
}

/// Secondary (ghost) button
pub fn button_secondary(fb: &Framebuffer, x: u32, y: u32, w: u32, label: &str, ctx: &Context) {
    let (bg, fg, border) = if !ctx.enabled {
        (color::TRANSPARENT, color::TEXT_TERTIARY, color::BORDER_SUBTLE)
    } else {
        (color::SURFACE_2, color::TEXT_PRIMARY, color::BORDER_MID)
    };
    let bg_real = if bg == color::TRANSPARENT { color::SURFACE_1 } else { bg };
    draw_rounded_rect(fb, x, y, w, component::BTN_H, bg_real, border, radius::SM);
    let tx = x + (w.saturating_sub(label.len() as u32 * TypeRole::Body.char_width())) / 2;
    let ty = y + (component::BTN_H - TypeRole::Body.char_height()) / 2;
    typography::body(fb, tx, ty, label, fg);
}

// ── Label pair ────────────────────────────────────────────────────────────────

pub fn label_value(fb: &Framebuffer, x: u32, y: u32, key: &str, value: &str, value_color: u32) {
    typography::caption(fb, x, y, key);
    let vx = x + key.len() as u32 * TypeRole::Caption.char_width() + spacing::SM;
    typography::body(fb, vx, y, value, value_color);
}

// ── Divider ───────────────────────────────────────────────────────────────────

pub fn divider(fb: &Framebuffer, x: u32, y: u32, w: u32) {
    fb.hline(x, y, w, color::BORDER_SUBTLE);
}

// ── Badge ─────────────────────────────────────────────────────────────────────

/// Small numbered badge (e.g., notification count)
pub fn badge(fb: &Framebuffer, x: u32, y: u32, count: u32) {
    let acc = super::accent();
    fb.fill_rect(x, y, 18, 14, acc);
    let digit = if count > 9 { b'+' } else { b'0' + count as u8 };
    fb.draw_char(x + 5, y + 1, digit, color::TEXT_INVERSE, acc);
}

// ── Status dot ────────────────────────────────────────────────────────────────

pub fn status_dot(fb: &Framebuffer, x: u32, y: u32, label: &str, ok: bool) {
    let col = if ok { color::SUCCESS } else { color::DANGER };
    let dot_y = y + TypeRole::Body.char_height() / 2 - 3;
    fb.fill_rect(x, dot_y, 7, 7, col);
    typography::body(fb, x + 12, y, label, if ok { color::TEXT_PRIMARY } else { color::TEXT_SECONDARY });
}

// ── Progress bar ──────────────────────────────────────────────────────────────

pub fn progress_bar(fb: &Framebuffer, x: u32, y: u32, w: u32, h: u32,
                    pct: u32, danger_pct: u32) {
    let acc = super::accent();
    fb.fill_rect(x, y, w, h, color::GAUGE_TRACK);
    fb.draw_rect(x, y, w, h, color::BORDER_SUBTLE);

    let fill_w = (w * pct.min(100)) / 100;
    let col = if danger_pct > 0 && pct >= danger_pct { color::GAUGE_REDLINE } else { acc };
    if fill_w > 2 {
        fb.fill_rect(x + 1, y + 1, fill_w - 2, h.saturating_sub(2), col);
    }
}

// ── Toast / Notification ──────────────────────────────────────────────────────

pub fn toast(fb: &Framebuffer, x: u32, y: u32, message: &str, priority: crate::ncl::NotifPriority) {
    let acc = super::accent();
    let border = match priority {
        crate::ncl::NotifPriority::Info     => acc,
        crate::ncl::NotifPriority::Warning  => color::WARNING,
        crate::ncl::NotifPriority::Critical => color::DANGER,
    };

    draw_rounded_rect(fb, x, y, component::NOTIF_W, component::NOTIF_H,
        color::SURFACE_2, border, radius::MD);

    // Priority strip
    fb.fill_rect(x + 1, y + radius::SM, 3, component::NOTIF_H - radius::SM * 2, border);

    // Message — clipped to fit
    let max_chars = (component::NOTIF_W.saturating_sub(spacing::LG * 2)) / TypeRole::Body.char_width();
    let display = if message.len() > max_chars as usize {
        &message[..max_chars as usize]
    } else {
        message
    };
    let ty = y + (component::NOTIF_H - TypeRole::Body.char_height()) / 2;
    typography::body(fb, x + spacing::MD, ty, display, color::TEXT_PRIMARY);
}

// ── Tabs ─────────────────────────────────────────────────────────────────────

/// Draw a horizontal tab bar.
/// `active_idx` is the currently selected tab.
/// Returns the x position of each tab start (for click hit testing).
pub fn tabs(fb: &Framebuffer, x: u32, y: u32, labels: &[&str], active_idx: usize) {
    let acc = super::accent();
    let mut cx = x;
    for (i, label) in labels.iter().enumerate() {
        let w = label.len() as u32 * TypeRole::Body.char_width() + spacing::MD * 2;
        let tab_h = component::TITLEBAR_H;
        let is_active = i == active_idx;

        let bg     = if is_active { color::SURFACE_3 } else { color::TRANSPARENT };
        let fg     = if is_active { acc } else { color::TEXT_SECONDARY };
        let bg_real = if bg == color::TRANSPARENT { color::SURFACE_1 } else { bg };

        fb.fill_rect(cx, y, w, tab_h, bg_real);
        if is_active {
            fb.hline(cx, y + tab_h - 2, w, acc);
        }
        typography::body(fb, cx + spacing::MD, y + (tab_h - TypeRole::Body.char_height()) / 2, label, fg);
        cx += w + spacing::XS;
    }
}

// ── Sidebar ───────────────────────────────────────────────────────────────────

pub fn sidebar(fb: &Framebuffer, x: u32, y: u32, h: u32) {
    fb.fill_rect(x, y, component::SIDEBAR_W, h, color::SURFACE_1);
    fb.vline(x + component::SIDEBAR_W, y, h, color::BORDER_SUBTLE);
}

pub fn sidebar_item(fb: &Framebuffer, x: u32, y: u32, label: &str, active: bool) {
    let acc = super::accent();
    let w = component::SIDEBAR_W;
    let h = component::BTN_H + spacing::XS;
    let bg = if active { color::SURFACE_2 } else { color::TRANSPARENT };
    let bg_real = if bg == color::TRANSPARENT { color::SURFACE_1 } else { bg };
    fb.fill_rect(x, y, w, h, bg_real);
    if active {
        fb.fill_rect(x, y, 3, h, acc);
    }
    typography::body(fb, x + spacing::MD + if active { 6 } else { 3 }, y + spacing::SM, label,
        if active { acc } else { color::TEXT_SECONDARY });
}

// ── List item ─────────────────────────────────────────────────────────────────

pub fn list_item(fb: &Framebuffer, x: u32, y: u32, w: u32, primary: &str, secondary: &str, selected: bool) {
    let acc = super::accent();
    let bg = if selected { color::SURFACE_2 } else { color::TRANSPARENT };
    let bg_real = if bg == color::TRANSPARENT { color::SURFACE_0 } else { bg };
    let h = TypeRole::Body.line_height() * 2 + spacing::SM;

    fb.fill_rect(x, y, w, h, bg_real);
    if selected {
        fb.fill_rect(x, y, 3, h, acc);
    }
    typography::body(fb, x + spacing::MD, y + spacing::XS, primary, color::TEXT_PRIMARY);
    typography::caption(fb, x + spacing::MD, y + TypeRole::Body.line_height() + spacing::XS, secondary);
    divider(fb, x, y + h - 1, w);
}

// ── Toggle ────────────────────────────────────────────────────────────────────

pub fn toggle(fb: &Framebuffer, x: u32, y: u32, on: bool, label: &str) {
    let acc = super::accent();
    let track_col = if on { acc } else { color::BORDER_MID };
    let track_w = 36u32;
    let track_h = 18u32;

    // Track
    fb.fill_rect(x, y, track_w, track_h, track_col);
    fb.draw_rect(x, y, track_w, track_h, color::BORDER_STRONG);

    // Thumb
    let thumb_x = if on { x + track_w - 16 } else { x + 2 };
    fb.fill_rect(thumb_x, y + 2, 14, 14, color::TEXT_PRIMARY);

    // Label
    typography::body(fb, x + track_w + spacing::SM, y + 1, label, color::TEXT_PRIMARY);
}

// ── Chip / Tag ────────────────────────────────────────────────────────────────

pub fn chip(fb: &Framebuffer, x: u32, y: u32, text: &str, accent: bool) {
    let acc = super::accent();
    let bg     = if accent { acc } else { color::SURFACE_2 };
    let fg     = if accent { color::TEXT_INVERSE } else { color::TEXT_SECONDARY };
    let border = if accent { acc } else { color::BORDER_MID };
    let w = text.len() as u32 * TypeRole::Body.char_width() + spacing::SM * 2;
    let h = TypeRole::Body.char_height() + spacing::XS * 2;
    draw_rounded_rect(fb, x, y, w, h, bg, border, radius::SM);
    typography::body(fb, x + spacing::SM, y + spacing::XS, text, fg);
}

// ── Slider ────────────────────────────────────────────────────────────────────

pub fn slider(fb: &Framebuffer, x: u32, y: u32, w: u32, value_pct: u32, label: &str) {
    let acc = super::accent();
    let track_h = 4u32;
    let ty = y + TypeRole::Body.char_height() / 2 - track_h / 2;

    // Track
    fb.fill_rect(x, ty, w, track_h, color::GAUGE_TRACK);
    fb.draw_rect(x, ty, w, track_h, color::BORDER_SUBTLE);

    // Fill
    let fill = (w * value_pct.min(100)) / 100;
    if fill > 0 {
        fb.fill_rect(x, ty, fill, track_h, acc);
    }

    // Thumb
    let thumb_x = x + fill;
    fb.fill_rect(thumb_x.saturating_sub(6), ty.saturating_sub(4), 12, 12, acc);

    // Label
    typography::caption(fb, x + w + spacing::SM, ty.saturating_sub(2), label);
}

// ── Search bar ────────────────────────────────────────────────────────────────

pub fn search_bar(fb: &Framebuffer, x: u32, y: u32, w: u32, placeholder: &str, value: &str) {
    draw_rounded_rect(fb, x, y, w, component::INPUT_H, color::SURFACE_2, color::BORDER_MID, radius::SM);

    // Search icon placeholder (>) — minimal
    typography::body(fb, x + spacing::SM, y + (component::INPUT_H - TypeRole::Body.char_height()) / 2,
        ">", color::TEXT_TERTIARY);

    let text_x = x + spacing::SM + TypeRole::Body.char_width() + spacing::XS;
    let text_y = y + (component::INPUT_H - TypeRole::Body.char_height()) / 2;

    if value.is_empty() {
        typography::caption(fb, text_x, text_y, placeholder);
    } else {
        typography::body(fb, text_x, text_y, value, color::TEXT_PRIMARY);
        // Cursor
        let cursor_x = text_x + value.len() as u32 * TypeRole::Body.char_width();
        fb.vline(cursor_x, text_y, TypeRole::Body.char_height(), super::accent());
    }
}

// ── Section header ────────────────────────────────────────────────────────────

pub fn section_header(fb: &Framebuffer, x: u32, y: u32, w: u32, title: &str) {
    fb.fill_rect(x, y, w, TypeRole::Body.line_height() + spacing::XS, color::SURFACE_2);
    fb.hline(x, y + TypeRole::Body.line_height() + spacing::XS, w, color::BORDER_SUBTLE);
    typography::caption(fb, x + spacing::MD, y + spacing::XS, title);
}

// ── Primitives & Trigonometry ─────────────────────────────────────────────────

pub fn polar(cx: u32, cy: u32, r: i32, deg: i32) -> (i32, i32) {
    let d = (((deg % 360) + 360) % 360) as usize;
    let x = cx as i32 + r * COS[d] / 1000;
    let y = cy as i32 - r * SIN[d] / 1000;
    (x, y)
}

pub fn draw_circle_fb(fb: &Framebuffer, cx: u32, cy: u32, r: u32, col: u32) {
    let mut x = r as i32; let mut y = 0i32; let mut e = 0i32;
    while x >= y {
        for (px, py) in [
            (cx as i32+x, cy as i32+y),(cx as i32+y, cy as i32+x),
            (cx as i32-y, cy as i32+x),(cx as i32-x, cy as i32+y),
            (cx as i32-x, cy as i32-y),(cx as i32-y, cy as i32-x),
            (cx as i32+y, cy as i32-x),(cx as i32+x, cy as i32-y),
        ] {
            if px>=0&&py>=0&&(px as u32)<fb.width&&(py as u32)<fb.height {
                fb.put_pixel(px as u32, py as u32, col);
            }
        }
        y+=1; e+=1+2*y;
        if 2*(e-x)+1>0 { x-=1; e+=1-2*x; }
    }
}

pub fn draw_line_fb(fb: &Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, col: u32) {
    let (dx,dy)=((x1-x0).abs(),(y1-y0).abs());
    let (sx,sy)=(if x0<x1{1}else{-1},if y0<y1{1}else{-1});
    let mut e=dx-dy; let mut x=x0; let mut y=y0;
    loop {
        if x>=0&&y>=0&&(x as u32)<fb.width&&(y as u32)<fb.height {
            fb.put_pixel(x as u32, y as u32, col);
        }
        if x==x1&&y==y1{break;}
        let e2=2*e;
        if e2>-dy{e-=dy;x+=sx;}
        if e2<dx{e+=dx;y+=sy;}
    }
}

// ── Gauge ─────────────────────────────────────────────────────────────────────

pub fn gauge(fb: &Framebuffer, cx: u32, cy: u32, r: u32, value_pct: u32, label: &str) {
    let acc = super::accent();
    
    // Draw outer track (circle)
    draw_circle_fb(fb, cx, cy, r, color::BORDER_MID);
    draw_circle_fb(fb, cx, cy, r - 1, color::BORDER_MID);
    draw_circle_fb(fb, cx, cy, r - 5, color::SURFACE_3); // Inner bezel
    
    // Map pct (0-100) to degrees (e.g. 210 to -30)
    // 210 is bottom-left, -30 is bottom-right. Range = 240 degrees.
    let deg = 210 - (value_pct.min(100) as i32 * 240 / 100);
    
    // Draw needle
    let (ex, ey) = polar(cx, cy, (r - 8) as i32, deg);
    draw_line_fb(fb, cx as i32, cy as i32, ex, ey, acc);
    draw_line_fb(fb, cx as i32 + 1, cy as i32, ex, ey, acc);
    draw_line_fb(fb, cx as i32, cy as i32 + 1, ex, ey, acc);
    
    // Draw center cap
    draw_circle_fb(fb, cx, cy, 4, color::TEXT_PRIMARY);
    fb.fill_rect(cx - 2, cy - 2, 5, 5, color::TEXT_PRIMARY);
    
    // Draw label below gauge
    typography::caption(fb, cx.saturating_sub(typography::measure_width(label, TypeRole::Caption) / 2), cy + r + spacing::SM, label);
}

// Trig tables
pub static COS: [i32; 360] = [
    1000,999,999,998,997,996,994,992,990,987,984,981,978,974,970,965,961,956,951,945,
    939,933,927,920,913,906,898,891,882,874,866,857,848,838,829,819,809,798,788,777,
    766,754,743,731,719,707,694,682,669,656,642,629,615,601,587,573,559,544,529,515,
    500,484,469,453,438,422,406,390,374,358,342,325,309,292,275,258,241,224,207,190,
    173,156,139,121,104,87,70,52,35,17,0,-17,-35,-52,-70,-87,-104,-121,-139,-156,
    -173,-190,-207,-224,-241,-258,-275,-292,-309,-325,-342,-358,-374,-390,-406,-422,-438,-453,-469,-484,
    -500,-515,-529,-544,-559,-573,-587,-601,-615,-629,-642,-656,-669,-682,-694,-707,-719,-731,-743,-754,
    -766,-777,-788,-798,-809,-819,-829,-838,-848,-857,-866,-874,-882,-891,-898,-906,-913,-920,-927,-933,
    -939,-945,-951,-956,-961,-965,-970,-974,-978,-981,-984,-987,-990,-992,-994,-996,-997,-998,-999,-999,
    -1000,-999,-999,-998,-997,-996,-994,-992,-990,-987,-984,-981,-978,-974,-970,-965,-961,-956,-951,-945,
    -939,-933,-927,-920,-913,-906,-898,-891,-882,-874,-866,-857,-848,-838,-829,-819,-809,-798,-788,-777,
    -766,-754,-743,-731,-719,-707,-694,-682,-669,-656,-642,-629,-615,-601,-587,-573,-559,-544,-529,-515,
    -500,-484,-469,-453,-438,-422,-406,-390,-374,-358,-342,-325,-309,-292,-275,-258,-241,-224,-207,-190,
    -173,-156,-139,-121,-104,-87,-70,-52,-35,-17,0,17,35,52,70,87,104,121,139,156,
    173,190,207,224,241,258,275,292,309,325,342,358,374,390,406,422,438,453,469,484,
    500,515,529,544,559,573,587,601,615,629,642,656,669,682,694,707,719,731,743,754,
    766,777,788,798,809,819,829,838,848,857,866,874,882,891,898,906,913,920,927,933,
    939,945,951,956,961,965,970,974,978,981,984,987,990,992,994,996,997,998,999,999,
];
pub static SIN: [i32; 360] = [
    0,17,35,52,70,87,104,121,139,156,173,190,207,224,241,258,275,292,309,325,
    342,358,374,390,406,422,438,453,469,484,500,515,529,544,559,573,587,601,615,629,
    642,656,669,682,694,707,719,731,743,754,766,777,788,798,809,819,829,838,848,857,
    866,874,882,891,898,906,913,920,927,933,939,945,951,956,961,965,970,974,978,981,
    984,987,990,992,994,996,997,998,999,999,1000,999,999,998,997,996,994,992,990,987,
    984,981,978,974,970,965,961,956,951,945,939,933,927,920,913,906,898,891,882,874,
    866,857,848,838,829,819,809,798,788,777,766,754,743,731,719,707,694,682,669,656,
    642,629,615,601,587,573,559,544,529,515,500,484,469,453,438,422,406,390,374,358,
    342,325,309,292,275,258,241,224,207,190,173,156,139,121,104,87,70,52,35,17,
    0,-17,-35,-52,-70,-87,-104,-121,-139,-156,-173,-190,-207,-224,-241,-258,-275,-292,-309,-325,
    -342,-358,-374,-390,-406,-422,-438,-453,-469,-484,-500,-515,-529,-544,-559,-573,-587,-601,-615,-629,
    -642,-656,-669,-682,-694,-707,-719,-731,-743,-754,-766,-777,-788,-798,-809,-819,-829,-838,-848,-857,
    -866,-874,-882,-891,-898,-906,-913,-920,-927,-933,-939,-945,-951,-956,-961,-965,-970,-974,-978,-981,
    -984,-987,-990,-992,-994,-996,-997,-998,-999,-999,-1000,-999,-999,-998,-997,-996,-994,-992,-990,-987,
    -984,-981,-978,-974,-970,-965,-961,-956,-951,-945,-939,-933,-927,-920,-913,-906,-898,-891,-882,-874,
    -866,-857,-848,-838,-829,-819,-809,-798,-788,-777,-766,-754,-743,-731,-719,-707,-694,-682,-669,-656,
    -642,-629,-615,-601,-587,-573,-559,-544,-529,-515,-500,-484,-469,-453,-438,-422,-406,-390,-374,-358,
    -342,-325,-309,-292,-275,-258,-241,-224,-207,-190,-173,-156,-139,-121,-104,-87,-70,-52,-35,-17,
];
