//! PCI Configuration Space Scanner & Port I/O
//!
//! Provides support for scanning the PCI bus to discover the RTL8139 network card.

use core::arch::asm;

/// Read a byte from an I/O port
pub unsafe fn inb(port: u16) -> u8 {
    let val: u8;
    asm!("in al, dx", out("al") val, in("dx") port, options(nomem, nostack, preserves_flags));
    val
}

/// Write a byte to an I/O port
pub unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nomem, nostack, preserves_flags));
}

/// Read a 16-bit word from an I/O port
pub unsafe fn inw(port: u16) -> u16 {
    let val: u16;
    asm!("in ax, dx", out("ax") val, in("dx") port, options(nomem, nostack, preserves_flags));
    val
}

/// Write a 16-bit word to an I/O port
pub unsafe fn outw(port: u16, val: u16) {
    asm!("out dx, ax", in("dx") port, in("ax") val, options(nomem, nostack, preserves_flags));
}

/// Read a 32-bit doubleword from an I/O port
pub unsafe fn inl(port: u16) -> u32 {
    let val: u32;
    asm!("in eax, dx", out("eax") val, in("dx") port, options(nomem, nostack, preserves_flags));
    val
}

/// Write a 32-bit doubleword to an I/O port
pub unsafe fn outl(port: u16, val: u32) {
    asm!("out dx, eax", in("dx") port, in("eax") val, options(nomem, nostack, preserves_flags));
}

/// Read a 16-bit word from PCI configuration space
pub fn pci_read_word(bus: u8, slot: u8, func: u8, offset: u8) -> u16 {
    let address = ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xfc)
        | 0x8000_0000;

    unsafe {
        outl(0xCF8, address);
        ((inl(0xCFC) >> ((offset & 2) * 8)) & 0xffff) as u16
    }
}

/// Write a 16-bit word to PCI configuration space
pub fn pci_write_word(bus: u8, slot: u8, func: u8, offset: u8, val: u16) {
    let address = ((bus as u32) << 16)
        | ((slot as u32) << 11)
        | ((func as u32) << 8)
        | ((offset as u32) & 0xfc)
        | 0x8000_0000;

    unsafe {
        outl(0xCF8, address);
        // We need to preserve other bits in the register
        let current = inl(0xCFC);
        let shift = (offset & 2) * 8;
        let mask = !(0xffff << shift);
        let new_val = (current & mask) | ((val as u32) << shift);
        outl(0xCFC, new_val);
    }
}

/// Find a specific device on the PCI bus and return (bus, slot, func, io_port)
pub fn find_device(vendor_id: u16, device_id: u16) -> Option<(u8, u8, u8, u16)> {
    for bus in 0..=255 {
        for slot in 0..32 {
            for func in 0..8 {
                let val_vendor = pci_read_word(bus, slot, func, 0);
                if val_vendor == 0xFFFF {
                    if func == 0 { break; } // If func 0 doesn't exist, don't check other functions
                    continue;
                }
                let val_device = pci_read_word(bus, slot, func, 2);
                if val_vendor == vendor_id && val_device == device_id {
                    // Read BAR0 base register
                    let bar0_low = pci_read_word(bus, slot, func, 0x10) as u32;
                    let bar0_high = pci_read_word(bus, slot, func, 0x12) as u32;
                    let bar0 = bar0_low | (bar0_high << 16);
                    
                    // If bit 0 is 1, it's I/O space!
                    if (bar0 & 1) != 0 {
                        let io_port = (bar0 & 0xFFFFFFFC) as u16;
                        return Some((bus, slot, func, io_port));
                    }
                }
            }
        }
    }
    None
}
