//! ELM327 OBD-II adapter protocol (AT commands + ISO 15765-4 PID framing)
//!
//! Uses COM2 (0x2F8) when a real adapter is present; falls back to a
//! virtual ELM327 that responds with vehicle-aware simulated ECU data.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;
use spin::Mutex;

const COM2: u16 = 0x2F8;

pub static VIRTUAL_MODE: Mutex<bool> = Mutex::new(true);
static mut RX_BUF: [u8; 256] = [0; 256];
static mut RX_LEN: usize = 0;

fn com2_write_byte(byte: u8) {
    unsafe {
        loop {
            let status: u8;
            core::arch::asm!("in al, dx", in("dx") COM2 + 5, out("al") status);
            if status & 0x20 != 0 {
                break;
            }
        }
        core::arch::asm!("out dx, al", in("dx") COM2, in("al") byte);
    }
}

fn com2_read_byte() -> Option<u8> {
    unsafe {
        let status: u8;
        core::arch::asm!("in al, dx", in("dx") COM2 + 5, out("al") status);
        if status & 0x01 != 0 {
            let byte: u8;
            core::arch::asm!("in al, dx", in("dx") COM2, out("al") byte);
            Some(byte)
        } else {
            None
        }
    }
}

fn com2_init() {
    unsafe {
        core::arch::asm!("out dx, al", in("dx") COM2 + 1, in("al") 0x00u8); // disable interrupts
        core::arch::asm!("out dx, al", in("dx") COM2 + 3, in("al") 0x80u8); // DLAB
        core::arch::asm!("out dx, al", in("dx") COM2 + 0, in("al") 0x01u8); // 115200 baud divisor low
        core::arch::asm!("out dx, al", in("dx") COM2 + 1, in("al") 0x00u8); // divisor high
        core::arch::asm!("out dx, al", in("dx") COM2 + 3, in("al") 0x03u8); // 8N1
        core::arch::asm!("out dx, al", in("dx") COM2 + 2, in("al") 0xC7u8); // FIFO on
    }
}

pub fn init_adapter() -> bool {
    com2_init();
    *VIRTUAL_MODE.lock() = true;
    unsafe { RX_LEN = 0; }

    // Probe real adapter with ATZ
    send_raw(b"ATZ\r");
    if wait_response(500) {
        let resp = response_string();
        if resp.contains("ELM") || resp.contains("OK") || resp.contains("?") {
            *VIRTUAL_MODE.lock() = false;
            send_raw(b"ATE0\r");
            wait_response(200);
            send_raw(b"ATL0\r");
            wait_response(200);
            send_raw(b"ATSP0\r");
            wait_response(200);
            crate::serial::print("OBD: Real ELM327 adapter detected on COM2.\n");
            return true;
        }
    }

    crate::serial::print("OBD: Virtual ELM327 adapter active (COM2 probe failed).\n");
    true
}

fn send_raw(data: &[u8]) {
    for &b in data {
        com2_write_byte(b);
    }
}

fn wait_response(spin_count: u32) -> bool {
    unsafe { RX_LEN = 0; }
    for _ in 0..spin_count {
        if let Some(b) = com2_read_byte() {
            unsafe {
                if RX_LEN < RX_BUF.len() {
                    RX_BUF[RX_LEN] = b;
                    RX_LEN += 1;
                }
                if b == b'>' || b == b'\r' {
                    return true;
                }
            }
        }
        for _ in 0..1000 {
            unsafe { core::arch::asm!("pause") };
        }
    }
    unsafe { RX_LEN > 0 }
}

fn response_string() -> String {
    unsafe {
        String::from_utf8_lossy(&RX_BUF[..RX_LEN]).into_owned()
    }
}

/// Send an AT or OBD command and return the raw response line.
pub fn send_command(cmd: &str) -> Result<String, &'static str> {
    if *VIRTUAL_MODE.lock() {
        return Ok(virtual_response(cmd));
    }

    let mut frame = String::from(cmd);
    if !frame.ends_with('\r') {
        frame.push('\r');
    }
    send_raw(frame.as_bytes());
    if wait_response(2000) {
        Ok(response_string())
    } else {
        Err("ELM327 timeout")
    }
}

fn virtual_response(cmd: &str) -> String {
    let upper = cmd.trim().to_ascii_uppercase();

    if upper == "ATZ" || upper.starts_with("ATZ") {
        return String::from("ELM327 v1.5\r\n>");
    }
    if upper.starts_with("ATE") || upper.starts_with("ATL") || upper.starts_with("ATS") {
        return String::from("OK\r\n>");
    }
    if upper.starts_with("ATSP") {
        return String::from("OK\r\nAUTO, ISO 15765-4 (CAN 11/500)\r\n>");
    }

    // OBD mode: strip spaces, send as hex request
    let hex: String = upper.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() >= 4 {
        return virtual_pid_response(&hex);
    }

    String::from("?\r\n>")
}

fn virtual_pid_response(pid_hex: &str) -> String {
    match pid_hex {
        "0100" => String::from("41 00 BE 1F A8 13\r\n>"),
        "010C" => {
            let t = unsafe { super::sim_ticks() };
            let fluc = (t % 15) * 5;
            let spark = *super::SPARK_ADVANCE.lock() as u32;
            let rpm = 2080 + fluc + spark * 10;
            let raw = rpm * 4;
            format!("41 0C {:02X} {:02X}\r\n>", (raw >> 8) & 0xFF, raw & 0xFF)
        }
        "010D" => {
            let t = unsafe { super::sim_ticks() };
            let boost = *super::TARGET_BOOST_PSI.lock() as u32;
            let spark = *super::SPARK_ADVANCE.lock() as u32;
            let speed = 62 + (t % 7) + spark / 2 + boost / 2;
            format!("41 0D {:02X}\r\n>", speed.min(255))
        }
        "0105" => String::from("41 05 7B\r\n>"), // 123 - 40 = 83C... use 95C -> 0x7B approx
        "03" | "0103" => {
            let dtcs = super::ACTIVE_DTCS.lock();
            if dtcs.is_empty() {
                String::from("43 00\r\n>")
            } else {
                let mut resp = String::from("43 ");
                for code in dtcs.iter() {
                    if let Some(bytes) = dtc_to_bytes(code) {
                        resp.push_str(&bytes);
                        resp.push(' ');
                    }
                }
                resp.push_str("\r\n>");
                resp
            }
        }
        "04" | "0104" => String::from("44\r\n>"),
        _ => String::from("NO DATA\r\n>"),
    }
}

fn dtc_to_bytes(code: &str) -> Option<String> {
    if code.len() != 5 {
        return None;
    }
    let mut chars = code.chars();
    let first = chars.next()?;
    let d1 = chars.next()?.to_digit(10)? as u8;
    let d2 = chars.next()?.to_digit(16)? as u8;
    let d3 = chars.next()?.to_digit(16)? as u8;
    let d4 = chars.next()?.to_digit(16)? as u8;

    let prefix = match first {
        'P' => 0u8,
        'C' => 1,
        'B' => 2,
        'U' => 3,
        _ => return None,
    };
    Some(format!("{:02X}{:02X}", (prefix << 6) | (d1 << 4) | d2, (d3 << 4) | d4))
}

/// Parse ELM327 hex response into a numeric PID value.
pub fn parse_pid_value(pid: &str, response: &str) -> Option<u32> {
    let clean_pid: String = pid.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    let bytes: Vec<u8> = response
        .split_whitespace()
        .filter_map(|s| u8::from_str_radix(s, 16).ok())
        .collect();

    if bytes.len() < 3 || bytes[0] != 0x41 {
        return None;
    }

    match clean_pid.as_str() {
        "010C" if bytes.len() >= 4 => {
            Some(((bytes[2] as u32) << 8 | bytes[3] as u32) / 4)
        }
        "010D" if bytes.len() >= 3 => Some(bytes[2] as u32),
        "0105" if bytes.len() >= 3 => Some(bytes[2].saturating_sub(40) as u32),
        "0111" if bytes.len() >= 3 => Some((bytes[2] as u32 * 100) / 255),
        _ => None,
    }
}
