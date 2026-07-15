//! NovOS PC Speaker Driver
//!
//! Uses the 8253 PIT (Programmable Interval Timer) + PC speaker
//! to generate tones. This is how we get engine sounds on boot.

pub mod music;

use core::arch::asm;

const PIT_CH2:    u16 = 0x42;  // PIT channel 2 data
const PIT_CMD:    u16 = 0x43;  // PIT command register
const KB_CTRL:    u16 = 0x61;  // Keyboard controller (also controls speaker)
const PIT_FREQ:   u32 = 1193180; // Base PIT frequency in Hz

/// Play a tone at given frequency (Hz) for duration (milliseconds)
pub fn play_tone(freq: u32, duration_ms: u32) {
    if freq == 0 {
        silence();
        wait(duration_ms);
        return;
    }

    let divisor = PIT_FREQ / freq;

    unsafe {
        // Configure PIT channel 2 for square wave
        asm!("out dx, al",
            in("dx") PIT_CMD,
            in("al") 0xB6u8,  // channel 2, lobyte/hibyte, square wave
            options(nostack));

        // Set frequency divisor
        asm!("out dx, al",
            in("dx") PIT_CH2,
            in("al") (divisor & 0xFF) as u8,
            options(nostack));
        asm!("out dx, al",
            in("dx") PIT_CH2,
            in("al") ((divisor >> 8) & 0xFF) as u8,
            options(nostack));

        // Enable speaker (bits 0 and 1 of port 0x61)
        let mut ctrl: u8;
        asm!("in al, dx",
            in("dx") KB_CTRL,
            out("al") ctrl,
            options(nostack));
        ctrl |= 0x03;
        asm!("out dx, al",
            in("dx") KB_CTRL,
            in("al") ctrl,
            options(nostack));
    }

    if duration_ms > 0 {
        wait(duration_ms);
        silence();
    }
}

pub fn stop_tone() {
    silence();
}

/// Stop the speaker
pub fn silence() {
    unsafe {
        let mut ctrl: u8;
        asm!("in al, dx",
            in("dx") KB_CTRL,
            out("al") ctrl,
            options(nostack));
        ctrl &= 0xFC; // clear bits 0 and 1
        asm!("out dx, al",
            in("dx") KB_CTRL,
            in("al") ctrl,
            options(nostack));
    }
}

/// Busy-wait for approximately ms milliseconds
/// (rough timing based on CPU loop — not precise)
pub fn wait(ms: u32) {
    for _ in 0..ms {
        for _ in 0..10000u32 {
            unsafe { asm!("pause", options(nostack)) };
        }
    }
}

/// Play the NovOS engine startup sequence
/// Simulates an engine cranking and coming to idle
pub fn play_engine_start() {
    // 1. Cranking (Chuh-chuh-chuh)
    for _ in 0..6 {
        play_tone(40, 40);
        silence();
        wait(20);
        play_tone(45, 40);
        silence();
        wait(20);
    }

    // 2. Engine catches! (Fast rev)
    let mut rpm = 45u32;
    while rpm < 180 {
        play_tone(rpm, 10);
        play_tone(rpm + 10, 10);
        rpm += 6;
    }

    // Hold high rev briefly
    for _ in 0..15 {
        play_tone(180, 5);
        play_tone(195, 5);
        play_tone(170, 5);
    }

    // 3. Drop down to idle
    let mut rpm = 180u32;
    while rpm > 60 {
        play_tone(rpm, 15);
        play_tone(rpm + 15, 15);
        rpm -= 8;
    }

    silence();
    
    // Start continuous idle sequence
    crate::speaker::music::play();
}

/// Play a short notification beep
pub fn beep() {
    play_tone(880, 80);
}

/// Play error sound
pub fn error_sound() {
    play_tone(200, 150);
    silence();
    wait(50);
    play_tone(150, 150);
}

/// Play NOV online sound — ascending pleasant tones
pub fn nov_online() {
    play_tone(523, 80);  // C5
    play_tone(659, 80);  // E5
    play_tone(784, 120); // G5
}
