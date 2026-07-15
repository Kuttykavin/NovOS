//! Voice command interface — keyword detection for hands-free NOV queries
//!
//! Stage 14 foundation: matches spoken-style phrases typed or received via serial.

use alloc::string::String;
use alloc::vec::Vec;

pub static VOICE_ENABLED: spin::Mutex<bool> = spin::Mutex::new(true);

pub fn init() {
    crate::serial::print("VOICE: Keyword engine ready. Say 'hey nov ...' or type voice commands.\n");
}

/// Try to interpret input as a voice command. Returns NOV response lines if matched.
pub fn try_voice_command(input: &str) -> Option<Vec<String>> {
    if !*VOICE_ENABLED.lock() {
        return None;
    }

    let lower = to_lower(input);

    if !(lower.contains("hey nov") || lower.starts_with("nov listen") || lower.starts_with("@nov")) {
        return None;
    }

    let query = extract_query(&lower);
    Some(crate::nov::ask_question(&query))
}

fn extract_query(lower: &str) -> String {
    for prefix in ["hey nov,", "hey nov ", "nov listen ", "@nov "] {
        if let Some(rest) = lower.strip_prefix(prefix) {
            return String::from(rest.trim());
        }
    }
    if let Some(idx) = lower.find("hey nov") {
        return String::from(lower[idx + 7..].trim().trim_start_matches(',').trim());
    }
    String::from(lower)
}

fn to_lower(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// Speak response via PC speaker tone pattern (TTS placeholder).
pub fn speak(lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    crate::speaker::beep();
    crate::serial::print("[VOICE TTS] ");
    for line in lines {
        crate::serial::print(line);
        crate::serial::print("\n");
    }
}
