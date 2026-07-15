//! ATA/IDE PIO disk driver (Primary Master)
//!
//! Provides 512-byte sector read/write for persistent VFS storage in QEMU
//! via `-hda novos-disk.img`.

use crate::ik::interrupts::{inb, outb};
use spin::Mutex;

const DATA: u16 = 0x1F0;
const SECCOUNT: u16 = 0x1F2;
const SECNUM: u16 = 0x1F3;
const CYLLOW: u16 = 0x1F4;
const CYLHI: u16 = 0x1F5;
const DRIVE: u16 = 0x1F6;
const STATUS: u16 = 0x1F7;
const CMD: u16 = 0x1F7;
const ALT: u16 = 0x3F6;

const CMD_READ: u8 = 0x20;
const CMD_WRITE: u8 = 0x30;
const CMD_IDENTIFY: u8 = 0xEC;

pub static DISK_PRESENT: Mutex<bool> = Mutex::new(false);

fn wait_ready() -> bool {
    for _ in 0..100_000 {
        unsafe {
            let status = inb(STATUS);
            if status & 0x80 == 0 {
                return true;
            }
        }
    }
    false
}

fn wait_drq() -> bool {
    for _ in 0..100_000 {
        unsafe {
            let status = inb(STATUS);
            if status & 0x08 != 0 {
                return true;
            }
            if status & 0x01 != 0 {
                return false;
            }
        }
    }
    false
}

fn select_lba(lba: u32) {
    unsafe {
        outb(DRIVE, 0xE0 | ((lba >> 24) as u8 & 0x0F));
        outb(SECNUM, lba as u8);
        outb(CYLLOW, (lba >> 8) as u8);
        outb(CYLHI, (lba >> 16) as u8);
        outb(SECCOUNT, 1);
    }
}

pub fn init() -> bool {
    unsafe {
        outb(ALT, 0x00);
        outb(DRIVE, 0xE0);
        outb(SECCOUNT, 0);
        outb(SECNUM, 0);
        outb(CYLLOW, 0);
        outb(CYLHI, 0);
        outb(CMD, CMD_IDENTIFY);
    }

    if !wait_drq() {
        crate::serial::print("ATA: No primary master disk detected.\n");
        *DISK_PRESENT.lock() = false;
        return false;
    }

    // Drain 256 words from identify buffer
    unsafe {
        for _ in 0..256 {
            core::arch::asm!(
                "in ax, dx",
                in("dx") DATA,
                out("ax") _,
                options(nostack)
            );
        }
    }

    *DISK_PRESENT.lock() = true;
    crate::serial::print("ATA: Primary master disk online.\n");
    true
}

pub fn read_sector(lba: u32, buf: &mut [u8; 512]) -> Result<(), &'static str> {
    if !*DISK_PRESENT.lock() {
        return Err("No disk");
    }
    if !wait_ready() {
        return Err("Disk not ready");
    }

    select_lba(lba);
    unsafe { outb(CMD, CMD_READ); }

    if !wait_drq() {
        return Err("Read timeout");
    }

    unsafe {
        for i in 0..256 {
            let word: u16;
            core::arch::asm!(
                "in ax, dx",
                in("dx") DATA,
                out("ax") word,
                options(nostack)
            );
            buf[i * 2] = word as u8;
            buf[i * 2 + 1] = (word >> 8) as u8;
        }
    }
    Ok(())
}

pub fn write_sector(lba: u32, buf: &[u8; 512]) -> Result<(), &'static str> {
    if !*DISK_PRESENT.lock() {
        return Err("No disk");
    }
    if !wait_ready() {
        return Err("Disk not ready");
    }

    select_lba(lba);
    unsafe { outb(CMD, CMD_WRITE); }

    if !wait_drq() {
        return Err("Write timeout");
    }

    unsafe {
        for i in 0..256 {
            let word = u16::from_le_bytes([buf[i * 2], buf[i * 2 + 1]]);
            core::arch::asm!(
                "out dx, ax",
                in("dx") DATA,
                in("ax") word,
                options(nostack)
            );
        }
    }

    if !wait_ready() {
        return Err("Write flush timeout");
    }
    Ok(())
}
