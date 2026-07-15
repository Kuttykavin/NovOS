//! Serial port output (COM1)
//! Lets us debug even when VGA isn't working.
//! QEMU forwards serial to stdio with -serial stdio

const COM1: u16 = 0x3F8;

/// Write a single byte to COM1
fn write_byte(byte: u8) {
    unsafe {
        // Wait until transmit buffer is empty
        loop {
            let status: u8;
            core::arch::asm!(
                "in al, dx",
                in("dx") COM1 + 5,
                out("al") status,
            );
            if status & 0x20 != 0 {
                break;
            }
        }
        // Send the byte
        core::arch::asm!(
            "out dx, al",
            in("dx") COM1,
            in("al") byte,
        );
    }
}

/// Print a string to serial
pub fn print(s: &str) {
    for byte in s.bytes() {
        if byte == b'\n' {
            write_byte(b'\r');
        }
        write_byte(byte);
    }
}

/// Print a hex value to serial for debugging
pub fn print_hex(val: u64) {
    print("0x");
    let hex = b"0123456789ABCDEF";
    for i in (0..16).rev() {
        let nibble = ((val >> (i * 4)) & 0xF) as usize;
        write_byte(hex[nibble]);
    }
}

/// Read a byte from COM1 if available
pub fn read_byte() -> Option<u8> {
    unsafe {
        let status: u8;
        core::arch::asm!(
            "in al, dx",
            in("dx") COM1 + 5,
            out("al") status,
        );
        if status & 0x01 != 0 {
            let byte: u8;
            core::arch::asm!(
                "in al, dx",
                in("dx") COM1,
                out("al") byte,
            );
            Some(byte)
        } else {
            None
        }
    }
}
