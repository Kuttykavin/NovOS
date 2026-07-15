//! NovOS Keyboard Driver
//! 
//! PS/2 keyboard via x86 I/O ports.
//! Reads scancodes from port 0x60 and translates to characters.

mod scancode;
pub use scancode::ScancodeSet;

use spin::Mutex;

/// PS/2 keyboard data port
const KB_DATA_PORT: u16 = 0x60;
/// PS/2 keyboard status port  
const KB_STATUS_PORT: u16 = 0x64;

#[derive(Clone, Copy, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

pub static MODIFIERS: Mutex<Modifiers> = Mutex::new(Modifiers { ctrl: false, shift: false, alt: false });

/// Input buffer — stores typed characters
pub static INPUT_BUFFER: Mutex<InputBuffer> = Mutex::new(InputBuffer::new());

pub struct InputBuffer {
    buf: [u8; 256],
    read:  usize,
    write: usize,
}

impl InputBuffer {
    pub const fn new() -> Self {
        InputBuffer { buf: [0; 256], read: 0, write: 0 }
    }

    pub fn push(&mut self, c: u8) {
        let next = (self.write + 1) % 256;
        if next != self.read {
            self.buf[self.write] = c;
            self.write = next;
        }
    }

    pub fn pop(&mut self) -> Option<u8> {
        if self.read == self.write {
            None
        } else {
            let c = self.buf[self.read];
            self.read = (self.read + 1) % 256;
            Some(c)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.read == self.write
    }
}

/// Read a scancode from the keyboard port
pub fn read_scancode() -> Option<u8> {
    unsafe {
        let status: u8;
        core::arch::asm!(
            "in al, dx",
            in("dx") KB_STATUS_PORT,
            out("al") status,
        );
        // Bit 0 of status = output buffer full
        if status & 1 != 0 {
            let scancode: u8;
            core::arch::asm!(
                "in al, dx",
                in("dx") KB_DATA_PORT,
                out("al") scancode,
            );
            Some(scancode)
        } else {
            None
        }
    }
}

/// Process a scancode and push the character to the input buffer
pub fn handle_scancode(scancode: u8) {
    let is_release = scancode & 0x80 != 0;
    let base_code = scancode & 0x7F;

    let mut mods_state = crate::ik::interrupts::without_interrupts(|| *MODIFIERS.lock());
    match base_code {
        0x1D => { mods_state.ctrl = !is_release; }
        0x2A | 0x36 => { mods_state.shift = !is_release; }
        0x38 => { mods_state.alt = !is_release; }
        _ => {}
    }
    crate::ik::interrupts::without_interrupts(|| *MODIFIERS.lock() = mods_state);

    if is_release { return; }

    if let Some(mut c) = scancode::translate(base_code, mods_state.shift) {
        if mods_state.ctrl {
            if c >= b'a' && c <= b'z' {
                c = c - b'a' + 1;
            } else if c >= b'A' && c <= b'Z' {
                c = c - b'A' + 1;
            } else if c == b' ' {
                c = 0x01; // Map Ctrl+Space to 0x01 (our existing Nova hotkey)
            }
        }
        crate::ik::interrupts::without_interrupts(|| INPUT_BUFFER.lock().push(c));
    }
}



/// Block until a character is available, then return it
pub fn read_char() -> u8 {
    loop {
        if let Some(c) = crate::ik::interrupts::without_interrupts(|| INPUT_BUFFER.lock().pop()) {
            return c;
        }
        // Halt until next interrupt fires (keyboard will wake us)
        unsafe { core::arch::asm!("hlt") };
    }
}

/// Read a full line (until Enter), displaying characters as typed
pub fn read_line(buf: &mut [u8]) -> usize {
    let mut pos = 0;
    loop {
        let c = read_char();
        match c {
            b'\n' | b'\r' => {
                crate::vga::print("\n");
                break;
            }
            0x08 => {
                // Backspace
                if pos > 0 {
                    pos -= 1;
                    crate::vga::print("\x08 \x08");
                }
            }
            c if c >= 0x20 && c < 0x7F => {
                // Printable character
                if pos < buf.len() - 1 {
                    buf[pos] = c;
                    pos += 1;
                    // Echo to screen
                    crate::vga::put_byte(c, 
                        crate::vga::Color::White, 
                        crate::vga::Color::Black);
                }
            }
            _ => {}
        }
    }
    buf[pos] = 0;
    pos
}
