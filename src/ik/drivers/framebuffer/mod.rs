//! NovOS Framebuffer Driver
//!
//! Pixel-level drawing on the VESA/VBE framebuffer.
//! This replaces VGA text mode with full graphical control.

use spin::Mutex;
use core::sync::atomic::{AtomicU32, Ordering};

/// Framebuffer state — set by multiboot2 info
pub static FB: Mutex<Framebuffer> = Mutex::new(Framebuffer::new());

pub static FB_WIDTH: AtomicU32 = AtomicU32::new(1024);
pub static FB_HEIGHT: AtomicU32 = AtomicU32::new(768);

pub struct Framebuffer {
    pub addr:   u64,
    pub width:  u32,
    pub height: u32,
    pub pitch:  u32,   // bytes per row
    pub bpp:    u8,    // bits per pixel
    pub ready:  bool,
}

impl Framebuffer {
    pub const fn new() -> Self {
        Framebuffer {
            addr: 0, width: 0, height: 0,
            pitch: 0, bpp: 0, ready: false,
        }
    }

    pub fn init(&mut self, addr: u64, width: u32, height: u32, pitch: u32, bpp: u8) {
        self.addr   = addr;
        self.width  = width;
        self.height = height;
        self.pitch  = pitch;
        self.bpp    = bpp;
        self.ready  = true;
        FB_WIDTH.store(width, Ordering::SeqCst);
        FB_HEIGHT.store(height, Ordering::SeqCst);
    }

    /// Draw a single pixel at (x, y) with 32-bit ARGB color
    #[inline]
    pub fn put_pixel(&self, x: u32, y: u32, color: u32) {
        if !self.ready || x >= self.width || y >= self.height {
            return;
        }
        let offset = (y * self.pitch + x * (self.bpp as u32 / 8)) as usize;
        unsafe {
            let ptr = (self.addr as usize + offset) as *mut u32;
            ptr.write_volatile(color);
        }
    }

    /// Fill a rectangle with a solid color
    pub fn fill_rect(&self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        for row in y..y.saturating_add(h).min(self.height) {
            for col in x..x.saturating_add(w).min(self.width) {
                self.put_pixel(col, row, color);
            }
        }
    }

    /// Fill entire screen with a color
    pub fn clear(&self, color: u32) {
        self.fill_rect(0, 0, self.width, self.height, color);
    }

    /// Draw a horizontal line
    pub fn hline(&self, x: u32, y: u32, len: u32, color: u32) {
        self.fill_rect(x, y, len, 1, color);
    }

    /// Draw a vertical line
    pub fn vline(&self, x: u32, y: u32, len: u32, color: u32) {
        self.fill_rect(x, y, 1, len, color);
    }

    /// Draw a rectangle border (not filled)
    pub fn draw_rect(&self, x: u32, y: u32, w: u32, h: u32, color: u32) {
        self.hline(x, y, w, color);
        self.hline(x, y + h - 1, w, color);
        self.vline(x, y, h, color);
        self.vline(x + w - 1, y, h, color);
    }

    /// Draw text using our 8x16 bitmap font
    pub fn draw_char(&self, x: u32, y: u32, c: u8, fg: u32, bg: u32) {
        let glyph = crate::font::FONT[c as usize];
        for row in 0..16u32 {
            let bits = glyph[row as usize];
            for col in 0..8u32 {
                if bits & (0x80 >> col) != 0 {
                    self.put_pixel(x + col, y + row, fg);
                } else if bg != 0xFF_FF_FF_FF {
                    self.put_pixel(x + col, y + row, bg);
                }
            }
        }
    }

    /// Draw a string
    pub fn draw_str(&self, x: u32, y: u32, s: &str, fg: u32, bg: u32) {
        let mut cx = x;
        for c in s.bytes() {
            if c == b'\n' {
                return;
            }
            self.draw_char(cx, y, c, fg, bg);
            cx += 8;
            if cx + 8 > self.width { break; }
        }
    }

    /// Bresenham's Line Algorithm
    pub fn draw_line(&self, mut x0: i32, mut y0: i32, x1: i32, y1: i32, color: u32) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;

        loop {
            if x0 >= 0 && x0 < self.width as i32 && y0 >= 0 && y0 < self.height as i32 {
                self.put_pixel(x0 as u32, y0 as u32, color);
            }
            if x0 == x1 && y0 == y1 { break; }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }

    /// Bresenham's Circle Algorithm
    pub fn draw_circle(&self, cx: i32, cy: i32, r: i32, color: u32) {
        let mut x = -r;
        let mut y = 0;
        let mut err = 2 - 2 * r;
        loop {
            let pts = [
                (cx - x, cy + y), (cx - y, cy - x),
                (cx + x, cy - y), (cx + y, cy + x)
            ];
            for (px, py) in pts.iter() {
                if *px >= 0 && *px < self.width as i32 && *py >= 0 && *py < self.height as i32 {
                    self.put_pixel(*px as u32, *py as u32, color);
                }
            }
            let r_old = err;
            if r_old <= y {
                y += 1;
                err += y * 2 + 1;
            }
            if r_old > x || err > y {
                x += 1;
                err += x * 2 + 1;
            }
            if x >= 0 { break; }
        }
    }
}

/// Common colors (0x00RRGGBB)
pub mod color {
    pub const BLACK:       u32 = 0x00_00_00_00;
    pub const WHITE:       u32 = 0x00_FF_FF_FF;
    pub const RED:         u32 = 0x00_00_00_FF; // BGR
    pub const GREEN:       u32 = 0x00_00_FF_00;
    pub const BLUE:        u32 = 0x00_FF_00_00; // BGR
    pub const YELLOW:      u32 = 0x00_00_FF_FF; // BGR
    pub const CYAN:        u32 = 0x00_FF_FF_00; // BGR
    pub const ORANGE:      u32 = 0x00_00_80_FF; // BGR
    pub const DARK_GRAY:   u32 = 0x00_1A_1A_1A;
    pub const MID_GRAY:    u32 = 0x00_22_22_22;
    pub const LIGHT_GRAY:  u32 = 0x00_88_88_88;
    pub const CARBON:      u32 = 0x00_0D_0D_0D;
    pub const NOV_CYAN:    u32 = 0x00_FF_E5_00; // BGR: 0x00FFE500
    pub const NOV_YELLOW:  u32 = 0x00_00_CC_FF; // BGR
    pub const NOV_GREEN:   u32 = 0x00_88_FF_00; // BGR
    pub const NOV_RED:     u32 = 0x00_22_22_FF; // BGR
    pub const NOV_ORANGE:  u32 = 0x00_00_77_FF; // BGR
    pub const NOV_BG:      u32 = 0x00_10_08_08; // BGR deep dark
}
