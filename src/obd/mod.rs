//! OBD-II Diagnostics — ELM327 protocol + ECU simulation fallback

mod elm327;

use spin::Mutex;
use alloc::vec::Vec;
use alloc::string::String;
use alloc::format;

pub use elm327::{init_adapter, send_command, parse_pid_value, VIRTUAL_MODE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObdState {
    Disconnected,
    Connected,
}

pub static OBD_STATE: Mutex<ObdState> = Mutex::new(ObdState::Disconnected);
pub static ACTIVE_DTCS: Mutex<Vec<String>> = Mutex::new(Vec::new());

pub static TARGET_BOOST_PSI: Mutex<i32> = Mutex::new(14);
pub static SPARK_ADVANCE: Mutex<i32> = Mutex::new(14);

static mut SIM_TICKS: u32 = 0;

pub(crate) unsafe fn sim_ticks() -> u32 {
    SIM_TICKS
}

pub fn init() {
    *OBD_STATE.lock() = ObdState::Disconnected;
    ACTIVE_DTCS.lock().clear();
    elm327::init_adapter();
}

pub fn tick() {
    unsafe {
        SIM_TICKS = SIM_TICKS.wrapping_add(1);
    }
}

/// Connect to ECU via ELM327 adapter (AT handshake + protocol select).
pub fn connect() -> Result<(), &'static str> {
    send_command("ATZ")?;
    send_command("ATE0")?;
    send_command("ATSP0")?;
    *OBD_STATE.lock() = ObdState::Connected;
    Ok(())
}

pub fn populate_dtcs_for_vehicle(model: &str) {
    let mut dtcs = ACTIVE_DTCS.lock();
    dtcs.clear();
    if model.contains("Skyline") {
        dtcs.push(String::from("P0301"));
    } else if model.contains("Supra") {
        dtcs.push(String::from("P0420"));
    } else if model.contains("RX-7") || model.contains("RX7") {
        dtcs.push(String::from("P0171"));
    }
}

pub fn read_pid(pid: &str) -> Result<(u32, &'static str, &'static str), &'static str> {
    if *OBD_STATE.lock() != ObdState::Connected {
        return Err("Not connected to ECU");
    }

    let mut clean_pid = String::new();
    for c in pid.chars() {
        clean_pid.push(c.to_ascii_uppercase());
    }
    if !clean_pid.starts_with("01") && clean_pid.len() == 2 {
        clean_pid = format!("01{}", clean_pid);
    }

    let cmd = if clean_pid.len() == 4 {
        clean_pid.clone()
    } else {
        clean_pid.clone()
    };

    let response = send_command(&cmd)?;
    if let Some(val) = parse_pid_value(&clean_pid, &response) {
        let (unit, desc) = pid_metadata(&clean_pid);
        return Ok((val, unit, desc));
    }

    // Fallback to direct simulation if parse fails
    match clean_pid.as_str() {
        "010C" => {
            let t = unsafe { SIM_TICKS };
            let val = 2080 + (t % 15) * 5 + *SPARK_ADVANCE.lock() as u32 * 10;
            Ok((val, "RPM", "Engine RPM"))
        }
        "010D" => {
            let t = unsafe { SIM_TICKS };
            let val = 62 + (t % 7) + *SPARK_ADVANCE.lock() as u32 / 2 + *TARGET_BOOST_PSI.lock() as u32 / 2;
            Ok((val, "MPH", "Vehicle Speed"))
        }
        "0105" => Ok((95, "C", "Engine Coolant Temp")),
        "0111" => Ok((32, "%", "Throttle Position")),
        _ => Err("Unknown PID or no ECU response"),
    }
}

fn pid_metadata(pid: &str) -> (&'static str, &'static str) {
    match pid {
        "010C" => ("RPM", "Engine RPM"),
        "010D" => ("MPH", "Vehicle Speed"),
        "0105" => ("C", "Engine Coolant Temp"),
        "0111" => ("%", "Throttle Position"),
        _ => ("", "OBD PID"),
    }
}

pub fn has_active_dtcs() -> bool {
    !ACTIVE_DTCS.lock().is_empty()
}

pub fn clear_dtcs() {
    let _ = send_command("04");
    ACTIVE_DTCS.lock().clear();
}

pub fn read_dtcs_from_ecu() -> Vec<String> {
    let mut codes = Vec::new();
    if let Ok(resp) = send_command("03") {
        let bytes: Vec<u8> = resp
            .split_whitespace()
            .filter_map(|s| u8::from_str_radix(s, 16).ok())
            .collect();
        if bytes.len() >= 2 && bytes[0] == 0x43 {
            let count = bytes[1] as usize;
            let mut i = 2;
            for _ in 0..count {
                if i + 1 >= bytes.len() {
                    break;
                }
                if let Some(code) = bytes_to_dtc(bytes[i], bytes[i + 1]) {
                    codes.push(code);
                }
                i += 2;
            }
        }
    }
    if codes.is_empty() {
        codes = ACTIVE_DTCS.lock().clone();
    } else {
        *ACTIVE_DTCS.lock() = codes.clone();
    }
    codes
}

fn bytes_to_dtc(b1: u8, b2: u8) -> Option<String> {
    let prefix = match (b1 >> 6) & 0x03 {
        0 => 'P',
        1 => 'C',
        2 => 'B',
        3 => 'U',
        _ => return None,
    };
    let d1 = (b1 >> 4) & 0x03;
    let d2 = b1 & 0x0F;
    Some(format!("{}{:X}{}{:X}{:X}", prefix, d1, d2, (b2 >> 4) & 0x0F, b2 & 0x0F))
}
