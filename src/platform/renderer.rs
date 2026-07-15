//! NovOS Renderer Abstraction (Phase A)
//!
//! A Canvas trait that decouples all drawing from the raw framebuffer.
//! Apps and NDL components draw to a Canvas. The Canvas implementation
//! decides where pixels actually go (framebuffer, off-screen buffer, etc.)
//!
//! This is the foundation for:
//!   - Off-screen rendering (double buffering)
//!   - Per-window clipping (apps can't draw outside their bounds)
//!   - Future compositor support
//!   - Testing without a display

use crate::ndl::color;

// ── Canvas Trait ──────────────────────────────────────────────────────────────

pub trait Canvas {
    fn width(&self)  -> u32;
    fn height(&self) -> u32;

    fn put_pixel(&self, x: u32, y: u32, color: u32);

    // Default implementations built on put_pixel
    fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, col: u32) {
        let x_end = (x + w).min(self.width());
        let y_end = (y + h).min(self.height());
        for py in y..y_end {
            for px in x..x_end {
                self.put_pixel(px, py, col);
            }
        }
    }

    fn hline(&self, x: u32, y: u32, len: u32, col: u32) {
        self.fill_rect(x, y, len, 1, col);
    }

    fn vline(&self, x: u32, y: u32, len: u32, col: u32) {
        self.fill_rect(x, y, 1, len, col);
    }

    fn draw_rect(&self, x: u32, y: u32, w: u32, h: u32, col: u32) {
        self.hline(x, y, w, col);
        self.hline(x, y + h.saturating_sub(1), w, col);
        self.vline(x, y, h, col);
        self.vline(x + w.saturating_sub(1), y, h, col);
    }

    fn draw_char(&self, x: u32, y: u32, c: u8, fg: u32, bg: u32) {
        let glyph = crate::font::FONT[c as usize];
        for row in 0..16u32 {
            let bits = glyph[row as usize];
            for col in 0..8u32 {
                if bits & (0x80 >> col) != 0 {
                    self.put_pixel(x + col, y + row, fg);
                } else if bg != color::TRANSPARENT {
                    self.put_pixel(x + col, y + row, bg);
                }
            }
        }
    }

    fn draw_str(&self, x: u32, y: u32, s: &str, fg: u32, bg: u32) {
        let mut cx = x;
        for c in s.bytes() {
            if cx + 8 > self.width() { break; }
            self.draw_char(cx, y, c, fg, bg);
            cx += 8;
        }
    }

    fn clear(&self, col: u32) {
        self.fill_rect(0, 0, self.width(), self.height(), col);
    }
}

// ── FramebufferCanvas ─────────────────────────────────────────────────────────
// Wraps the real framebuffer — used by the WM and desktop

pub struct FramebufferCanvas;

impl Canvas for FramebufferCanvas {
    fn width(&self) -> u32 {
        crate::framebuffer::FB.lock().width
    }
    fn height(&self) -> u32 {
        crate::framebuffer::FB.lock().height
    }
    fn put_pixel(&self, x: u32, y: u32, color: u32) {
        crate::framebuffer::FB.lock().put_pixel(x, y, color);
    }
    fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, col: u32) {
        crate::framebuffer::FB.lock().fill_rect(x, y, w, h, col);
    }
    fn hline(&self, x: u32, y: u32, len: u32, col: u32) {
        crate::framebuffer::FB.lock().hline(x, y, len, col);
    }
    fn vline(&self, x: u32, y: u32, len: u32, col: u32) {
        crate::framebuffer::FB.lock().vline(x, y, len, col);
    }
    fn draw_char(&self, x: u32, y: u32, c: u8, fg: u32, bg: u32) {
        crate::framebuffer::FB.lock().draw_char(x, y, c, fg, bg);
    }
    fn draw_str(&self, x: u32, y: u32, s: &str, fg: u32, bg: u32) {
        crate::framebuffer::FB.lock().draw_str(x, y, s, fg, bg);
    }
    fn clear(&self, col: u32) {
        crate::framebuffer::FB.lock().clear(col);
    }
}

// ── ClippedCanvas ─────────────────────────────────────────────────────────────
// A canvas bounded to a window's content area.
// Apps draw to this — they physically cannot draw outside their window.

pub struct ClippedCanvas {
    pub x_off:  u32,  // content area x offset from screen origin
    pub y_off:  u32,  // content area y offset from screen origin
    pub width:  u32,
    pub height: u32,
}

impl ClippedCanvas {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        ClippedCanvas { x_off: x, y_off: y, width: w, height: h }
    }

    /// Create from a WM window's content area
    pub fn from_window(id: crate::wm::WinId) -> Option<Self> {
        crate::wm::get_content_area(id).map(|(x, y, w, h)| {
            ClippedCanvas::new(x, y, w, h)
        })
    }
}

impl Canvas for ClippedCanvas {
    fn width(&self)  -> u32 { self.width }
    fn height(&self) -> u32 { self.height }

    fn put_pixel(&self, x: u32, y: u32, color: u32) {
        if x < self.width && y < self.height {
            crate::framebuffer::FB.lock().put_pixel(
                self.x_off + x,
                self.y_off + y,
                color,
            );
        }
    }
}
