//! VGA Text Mode Driver
//!
//! NovOS communicates with the world through this buffer first.
//! 80x25 characters, each with a foreground and background color.

use core::fmt;
use core::fmt::Write;

/// VGA text buffer base address
const VGA_BUFFER: *mut u16 = 0xB8000 as *mut u16;
const VGA_WIDTH: usize = 80;
const VGA_HEIGHT: usize = 25;

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black       = 0,
    Blue        = 1,
    Green       = 2,
    Cyan        = 3,
    Red         = 4,
    Magenta     = 5,
    Brown       = 6,
    LightGray   = 7,
    DarkGray    = 8,
    LightBlue   = 9,
    LightGreen  = 10,
    LightCyan   = 11,
    LightRed    = 12,
    Pink        = 13,
    Yellow      = 14,
    White       = 15,
}

/// Encode foreground + background into a single color byte
fn color_code(fg: Color, bg: Color) -> u8 {
    (bg as u8) << 4 | (fg as u8)
}

/// Encode a character + color into a VGA entry (16-bit)
fn vga_entry(c: u8, fg: Color, bg: Color) -> u16 {
    (color_code(fg, bg) as u16) << 8 | (c as u16)
}

/// Global cursor state
static mut CURSOR_ROW: usize = 0;
static mut CURSOR_COL: usize = 0;

/// Clear the entire screen to black
pub fn clear() {
    for row in 0..VGA_HEIGHT {
        for col in 0..VGA_WIDTH {
            write_char_at(b' ', Color::White, Color::Black, row, col);
        }
    }
    unsafe {
        CURSOR_ROW = 0;
        CURSOR_COL = 0;
    }
}

/// Write a single character at a specific position
fn write_char_at(c: u8, fg: Color, bg: Color, row: usize, col: usize) {
    let index = row * VGA_WIDTH + col;
    unsafe {
        *VGA_BUFFER.add(index) = vga_entry(c, fg, bg);
    }
}

/// Scroll the screen up by one line
fn scroll() {
    for row in 1..VGA_HEIGHT {
        for col in 0..VGA_WIDTH {
            let src = (row * VGA_WIDTH + col) as isize;
            let dst = ((row - 1) * VGA_WIDTH + col) as isize;
            unsafe {
                *VGA_BUFFER.offset(dst) = *VGA_BUFFER.offset(src);
            }
        }
    }
    // Clear last row
    for col in 0..VGA_WIDTH {
        write_char_at(b' ', Color::White, Color::Black, VGA_HEIGHT - 1, col);
    }
}

/// Put a single byte onto the screen at the current cursor position
pub fn put_byte(c: u8, fg: Color, bg: Color) {
    unsafe {
        match c {
            b'\n' => {
                CURSOR_COL = 0;
                CURSOR_ROW += 1;
            }
            b'\r' => {
                CURSOR_COL = 0;
            }
            _ => {
                write_char_at(c, fg, bg, CURSOR_ROW, CURSOR_COL);
                CURSOR_COL += 1;
                if CURSOR_COL >= VGA_WIDTH {
                    CURSOR_COL = 0;
                    CURSOR_ROW += 1;
                }
            }
        }

        // Scroll if we've gone past the bottom
        if CURSOR_ROW >= VGA_HEIGHT {
            scroll();
            CURSOR_ROW = VGA_HEIGHT - 1;
        }
    }
}

/// Print a string with specific colors
pub fn print_colored(s: &str, fg: Color, bg: Color) {
    for byte in s.bytes() {
        put_byte(byte, fg, bg);
    }
}

/// Print a plain white string
pub fn print(s: &str) {
    print_colored(s, Color::White, Color::Black);
}

/// Print a number (usize) to VGA
pub fn print_number(mut n: usize) {
    if n == 0 {
        put_byte(b'0', Color::White, Color::Black);
        return;
    }
    let mut buf = [0u8; 20];
    let mut i = 0;
    while n > 0 {
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }
    while i > 0 {
        i -= 1;
        put_byte(buf[i], Color::White, Color::Black);
    }
}

/// A writer struct so we can use Rust's format! macros
pub struct VgaWriter;

impl fmt::Write for VgaWriter {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        print(s);
        Ok(())
    }
}

/// Formatted print macro for the kernel
#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {
        {
            use core::fmt::Write;
            let mut writer = $crate::vga::VgaWriter;
            writer.write_fmt(format_args!($($arg)*)).unwrap();
        }
    };
}

#[macro_export]
macro_rules! kprintln {
    () => ($crate::kprint!("\n"));
    ($($arg:tt)*) => ($crate::kprint!("{}\n", format_args!($($arg)*)));
}
