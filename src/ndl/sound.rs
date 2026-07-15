//! NDL Sound Engine
//!
//! Every sound in NovOS follows one acoustic identity.
//! Inspired by: BMW startup tone, Mercedes confirmation click,
//! Audi ambient sound design.
//!
//! Principles:
//!   - Never loud. Never startling.
//!   - Sounds confirm actions, never announce them.
//!   - Silence is as important as sound.
//!   - Each sound has a single frequency profile — consistent voice.
//!
//! All sounds are optional (user can disable in Settings).
//! All sounds pass through the Sound Engine — never called directly.

use crate::speaker;

// ── Sound Identity ────────────────────────────────────────────────────────────
//
// NovOS acoustic fingerprint:
//   Low-mid frequencies (200–800 Hz) — warm, not shrill
//   Short duration — decisive, not lingering
//   Harmonic intervals — professional, not random

// ── System Sounds ─────────────────────────────────────────────────────────────

/// Boot complete — "Engine running"
/// Three ascending notes: confirmation, readiness, invitation
pub fn startup() {
    if !enabled() { return; }
    // A minor third → perfect fifth → octave — automotive harmony
    speaker::play_tone(330, 80);  // E4 — base note
    speaker::wait(20);
    speaker::play_tone(392, 80);  // G4 — minor third
    speaker::wait(20);
    speaker::play_tone(494, 120); // B4 — fifth, holds longer
    speaker::wait(20);
    speaker::play_tone(659, 160); // E5 — octave, resolves
}

/// Shutdown — "Engine stopping"
/// Descending — graceful, not alarming
pub fn shutdown() {
    if !enabled() { return; }
    speaker::play_tone(659, 80);
    speaker::wait(15);
    speaker::play_tone(494, 80);
    speaker::wait(15);
    speaker::play_tone(392, 80);
    speaker::wait(15);
    speaker::play_tone(330, 200);
}

/// Notification — "Instrument alert"
/// Single soft chime — like a luxury car notification
pub fn notification() {
    if !enabled() { return; }
    speaker::play_tone(880, 40);
    speaker::wait(10);
    speaker::play_tone(1100, 60);
}

/// Warning — "Amber light"
/// Two pulses — attention without alarm
pub fn warning() {
    if !enabled() { return; }
    speaker::play_tone(440, 60);
    speaker::wait(40);
    speaker::play_tone(440, 60);
}

/// Error / Critical — "Fault detected"
/// Low descending — serious, not panicked
pub fn error() {
    if !enabled() { return; }
    speaker::play_tone(300, 80);
    speaker::wait(10);
    speaker::play_tone(250, 120);
}

/// Success / Confirmation — "System nominal"
/// Clean ascending two-note — satisfying
pub fn success() {
    if !enabled() { return; }
    speaker::play_tone(660, 60);
    speaker::wait(10);
    speaker::play_tone(880, 80);
}

/// Window open — "Door opening"
/// Very subtle — barely perceptible
pub fn window_open() {
    if !enabled() { return; }
    speaker::play_tone(1200, 20);
    speaker::wait(5);
    speaker::play_tone(1400, 15);
}

/// Window close — "Door closing"  
/// Soft mechanical click
pub fn window_close() {
    if !enabled() { return; }
    speaker::play_tone(600, 15);
    speaker::wait(5);
    speaker::play_tone(500, 20);
}

/// Button press — "Switch click"
/// Single tick — mechanical confirmation
pub fn click() {
    if !enabled() { return; }
    speaker::play_tone(800, 12);
}

/// Connection established — "Link active"
/// Two-note ascending — handshake complete
pub fn connect() {
    if !enabled() { return; }
    speaker::play_tone(550, 50);
    speaker::wait(10);
    speaker::play_tone(770, 70);
}

/// Disconnect — "Link lost"
/// Descending — clean, not alarming
pub fn disconnect() {
    if !enabled() { return; }
    speaker::play_tone(440, 50);
    speaker::wait(10);
    speaker::play_tone(330, 70);
}

/// Update / progress complete — "Stage complete"
pub fn complete() {
    if !enabled() { return; }
    speaker::play_tone(528, 40);
    speaker::wait(8);
    speaker::play_tone(660, 40);
    speaker::wait(8);
    speaker::play_tone(792, 60);
}

/// Hover — ultra subtle (optional, can be disabled separately)
pub fn hover() {
    if !enabled() { return; }
    speaker::play_tone(1800, 8); // barely audible
}

/// Garage car selected — "Ignition key"
pub fn car_selected() {
    if !enabled() { return; }
    speaker::play_tone(220, 30);
    speaker::wait(10);
    speaker::play_tone(330, 40);
    speaker::wait(10);
    speaker::play_tone(440, 60);
}

/// OBD connected — "ECU handshake"
pub fn obd_connect() {
    if !enabled() { return; }
    speaker::play_tone(400, 30);
    speaker::wait(5);
    speaker::play_tone(600, 30);
    speaker::wait(5);
    speaker::play_tone(800, 50);
}

/// DTC found — "Fault code active"
pub fn dtc_found() {
    if !enabled() { return; }
    speaker::play_tone(300, 60);
    speaker::wait(20);
    speaker::play_tone(300, 60);
}

// ── Sound State ───────────────────────────────────────────────────────────────

use spin::Mutex;

pub static SOUND_ENABLED: Mutex<bool> = Mutex::new(true);
pub static HOVER_SOUND:   Mutex<bool> = Mutex::new(false); // off by default

pub fn enabled() -> bool {
    *SOUND_ENABLED.lock()
}

pub fn set_enabled(v: bool) {
    *SOUND_ENABLED.lock() = v;
    let _ = crate::fs::write_file(
        "/config/sound.txt",
        if v { b"on\n".to_vec() } else { b"off\n".to_vec() },
    );
}

pub fn load_config() {
    if let Ok(bytes) = crate::fs::read_file("/config/sound.txt") {
        if let Ok(s) = core::str::from_utf8(&bytes) {
            *SOUND_ENABLED.lock() = s.trim() != "off";
        }
    }
}

pub fn init() {
    load_config();
    crate::serial::print("NDL Sound Engine: initialized\n");
}
