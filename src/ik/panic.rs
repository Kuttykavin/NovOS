//! NovOS Panic Handler
//!
//! When something goes wrong, NovOS tells you clearly and halts.
//! Nothing silent. Nothing hidden.

use core::panic::PanicInfo;
use crate::vga;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    vga::print_colored("\n\n[PANIC] ", vga::Color::LightRed, vga::Color::Black);
    vga::print_colored("NovOS encountered a fatal error\n", vga::Color::White, vga::Color::Black);

    if let Some(location) = info.location() {
        vga::print_colored("  Location: ", vga::Color::Yellow, vga::Color::Black);
        vga::print(location.file());
        vga::print(" line ");
        // Print line number manually (no format! in early boot)
        print_number(location.line());
        vga::print("\n");
    }

    vga::print_colored("  System halted.\n", vga::Color::LightGray, vga::Color::Black);

    // Halt forever
    loop {
        unsafe { core::arch::asm!("hlt") };
    }
}

/// Print a u32 number to VGA without using format!
fn print_number(mut n: u32) {
    if n == 0 {
        vga::print("0");
        return;
    }
    let mut buf = [0u8; 10];
    let mut i = 0;
    while n > 0 {
        buf[i] = b'0' + (n % 10) as u8;
        n /= 10;
        i += 1;
    }
    // Print in reverse
    while i > 0 {
        i -= 1;
        vga::put_byte(buf[i], vga::Color::White, vga::Color::Black);
    }
}
