//! NDL Typography System
//!
//! Not just fonts — a complete type hierarchy.
//! Every text element in NovOS belongs to a type role.
//! Type roles define: size, weight, color, spacing, usage context.
//!
//! NovOS uses an 8×16 bitmap font as its base.
//! Scale factors create the hierarchy.
//! Line height and letter spacing are generous — premium readability.
//!
//! Type Scale (inspired by Apple HIG and Material Design):
//!
//!   Display XL  — 4× scale   — splash screens, first boot
//!   Display L   — 3× scale   — section heroes, window titles
//!   Heading     — 2× scale   — panel headers, card titles
//!   Subheading  — 1.5× (sim) — section labels
//!   Body        — 1× scale   — all standard text
//!   Caption     — 1× small   — hints, timestamps, metadata
//!   Mono        — 1× scale   — terminal, code, PIDs, hex values

use crate::framebuffer::Framebuffer;
use crate::font::FONT;
use super::color;

// ── Type Roles ────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum TypeRole {
    DisplayXL,   // 4× — hero text, splash
    DisplayL,    // 3× — major headings
    Heading,     // 2× — panel titles, window headings
    Subheading,  // 1× bold-simulated — labels
    Body,        // 1× — standard content
    Caption,     // 1× dim — hints, metadata
    Mono,        // 1× — terminal, hex, values
}

impl TypeRole {
    pub fn scale(&self) -> u32 {
        match self {
            TypeRole::DisplayXL  => 4,
            TypeRole::DisplayL   => 3,
            TypeRole::Heading    => 2,
            TypeRole::Subheading => 1,
            TypeRole::Body       => 1,
            TypeRole::Caption    => 1,
            TypeRole::Mono       => 1,
        }
    }

    pub fn char_width(&self) -> u32 {
        8 * self.scale()
    }

    pub fn char_height(&self) -> u32 {
        16 * self.scale()
    }

    /// Default color for this type role
    pub fn default_color(&self) -> u32 {
        match self {
            TypeRole::DisplayXL  => super::AccentColor::Blue.value(), // uses accent
            TypeRole::DisplayL   => color::TEXT_PRIMARY,
            TypeRole::Heading    => color::TEXT_PRIMARY,
            TypeRole::Subheading => color::TEXT_PRIMARY,
            TypeRole::Body       => color::TEXT_PRIMARY,
            TypeRole::Caption    => color::TEXT_SECONDARY,
            TypeRole::Mono       => color::TEXT_SECONDARY,
        }
    }

    /// Line height multiplier (line height = char_height * line_height / 100)
    pub fn line_height_pct(&self) -> u32 {
        match self {
            TypeRole::DisplayXL  => 130,
            TypeRole::DisplayL   => 125,
            TypeRole::Heading    => 140, // more breathing room
            TypeRole::Subheading => 130,
            TypeRole::Body       => 150, // generous — premium readability
            TypeRole::Caption    => 120,
            TypeRole::Mono       => 125,
        }
    }

    pub fn line_height(&self) -> u32 {
        self.char_height() * self.line_height_pct() / 100
    }
}

// ── Text Rendering ────────────────────────────────────────────────────────────

/// Draw text using a specific type role.
/// This is the primary text rendering function for all NovOS UI.
pub fn draw(fb: &Framebuffer, x: u32, y: u32, text: &str, role: TypeRole, color: u32) {
    let scale = role.scale();
    let char_w = 8 * scale;

    let mut cx = x;
    for c in text.bytes() {
        if cx + char_w > fb.width { break; }
        draw_char_scaled(fb, cx, y, c, scale, color);
        cx += char_w;
    }
}

/// Draw text with role default color
pub fn draw_role(fb: &Framebuffer, x: u32, y: u32, text: &str, role: TypeRole) {
    draw(fb, x, y, text, role, role.default_color());
}

/// Measure text width for a given role
pub fn measure_width(text: &str, role: TypeRole) -> u32 {
    text.len() as u32 * role.char_width()
}

/// Center text horizontally within a width
pub fn center_x(text: &str, role: TypeRole, container_w: u32) -> u32 {
    let tw = measure_width(text, role);
    if container_w > tw { (container_w - tw) / 2 } else { 0 }
}

/// Draw centered text within a container
pub fn draw_centered(fb: &Framebuffer, container_x: u32, container_y: u32,
                     container_w: u32, text: &str, role: TypeRole, color: u32) {
    let tx = container_x + center_x(text, role, container_w);
    draw(fb, tx, container_y, text, role, color);
}

// ── Scaled character renderer ─────────────────────────────────────────────────

fn draw_char_scaled(fb: &Framebuffer, x: u32, y: u32, c: u8, scale: u32, col: u32) {
    let glyph = FONT[c as usize];
    for row in 0..16u32 {
        let bits = glyph[row as usize];
        for bit in 0..8u32 {
            if bits & (0x80 >> bit) != 0 {
                // Fill scale×scale block
                for dy in 0..scale {
                    for dx in 0..scale {
                        let px = x + bit * scale + dx;
                        let py = y + row * scale + dy;
                        if px < fb.width && py < fb.height {
                            fb.put_pixel(px, py, col);
                        }
                    }
                }
            }
        }
    }
}

// ── Convenient aliases ────────────────────────────────────────────────────────

pub fn display_xl(fb: &Framebuffer, x: u32, y: u32, text: &str, col: u32) {
    draw(fb, x, y, text, TypeRole::DisplayXL, col);
}

pub fn display_l(fb: &Framebuffer, x: u32, y: u32, text: &str, col: u32) {
    draw(fb, x, y, text, TypeRole::DisplayL, col);
}

pub fn heading(fb: &Framebuffer, x: u32, y: u32, text: &str, col: u32) {
    draw(fb, x, y, text, TypeRole::Heading, col);
}

pub fn body(fb: &Framebuffer, x: u32, y: u32, text: &str, col: u32) {
    draw(fb, x, y, text, TypeRole::Body, col);
}

pub fn caption(fb: &Framebuffer, x: u32, y: u32, text: &str) {
    draw(fb, x, y, text, TypeRole::Caption, color::TEXT_SECONDARY);
}

pub fn mono(fb: &Framebuffer, x: u32, y: u32, text: &str) {
    draw(fb, x, y, text, TypeRole::Mono, color::TEXT_SECONDARY);
}
