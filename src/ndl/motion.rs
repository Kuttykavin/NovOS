//! NDL Motion Engine
//!
//! Motion should communicate, never distract. (Principle 2)
//!
//! Every animation in NovOS has:
//!   - A named intent (what it communicates)
//!   - A defined duration (from NDL timing constants)
//!   - An easing curve (how it feels)
//!   - A direction (where things come from / go to)
//!
//! Vocabulary:
//!   "Door opens" not "window appears"
//!   "Engine starts" not "loading begins"
//!   "Instrument sweeps" not "progress bar fills"
//!
//! Easing curves (approximated with integer math, no floats):
//!   EaseOut     — fast start, slow end (things arriving)
//!   EaseIn      — slow start, fast end (things leaving)
//!   EaseInOut   — slow-fast-slow (premium, deliberate)
//!   Linear      — constant (progress bars, gauges only)
//!   Spring      — overshoot + settle (playful, confirmations)

// ── Timing Constants ──────────────────────────────────────────────────────────

pub mod timing {
    // Named durations — never use raw numbers in animation code
    pub const INSTANT:    u64 = 0;    // no perceptible delay
    pub const MICRO:      u64 = 50;   // hover highlight, button press feedback
    pub const FAST:       u64 = 100;  // dropdown appear, tooltip
    pub const STANDARD:   u64 = 200;  // window open/close, tab switch
    pub const DELIBERATE: u64 = 300;  // larger view transitions
    pub const SLOW:       u64 = 500;  // boot gauge sweep step
    pub const CINEMATIC:  u64 = 1000; // first boot, shutdown

    // Automotive-named equivalents (same values, different semantics)
    pub const IGNITION:   u64 = CINEMATIC; // system startup
    pub const GEAR_SHIFT: u64 = FAST;      // quick state change
    pub const CRUISE:     u64 = DELIBERATE;// smooth navigation
    pub const PARK:       u64 = STANDARD;  // settling into place
    pub const IDLE:       u64 = MICRO;     // subtle feedback
}

// ── Easing ────────────────────────────────────────────────────────────────────
//
// All easing functions take t in [0, 1000] and return [0, 1000]
// (scaled by 1000 to avoid floats)

pub struct Easing;

impl Easing {
    /// Linear — for gauges, progress bars
    pub fn linear(t: u32) -> u32 {
        t.min(1000)
    }

    /// EaseOut — for arriving elements (windows opening, panels sliding in)
    /// Fast at start, decelerates to rest — like a car door settling
    pub fn ease_out(t: u32) -> u32 {
        let t = t.min(1000);
        // 1 - (1-t)^2 scaled by 1000
        let inv = 1000 - t;
        1000 - (inv * inv) / 1000
    }

    /// EaseIn — for departing elements (windows closing, panels leaving)
    /// Slow start, accelerates — like a car pulling away
    pub fn ease_in(t: u32) -> u32 {
        let t = t.min(1000);
        (t * t) / 1000
    }

    /// EaseInOut — premium feel, deliberate transitions
    /// Used for tab changes, large view switches
    pub fn ease_in_out(t: u32) -> u32 {
        let t = t.min(1000);
        if t < 500 {
            2 * t * t / 1000
        } else {
            let t2 = t - 500;
            500 + (1000 - 2 * (500 - t2) * (500 - t2) / 1000)
        }
    }

    /// Spring (ease-fluid) — subtle overshoot, settles (confirmations, success states, gauges)
    pub fn ease_fluid(t: u32) -> u32 {
        let t = t.min(1000);
        if t < 800 {
            Self::ease_out(t * 1000 / 800)
        } else {
            // Overshoot and settle
            let phase = (t - 800) * 1000 / 200;
            let overshoot = 50 * (1000 - phase) / 1000;
            1000 + overshoot
        }
    }
    
    /// Spring alias
    pub fn spring(t: u32) -> u32 {
        Self::ease_fluid(t)
    }

    /// Mechanical (ease-mechanical) — cubic-bezier(0.1, 0.9, 0.2, 1) approximation
    /// Fast start, heavy deceleration. Mimics heavy physical mass snapping into place.
    pub fn ease_mechanical(t: u32) -> u32 {
        let t = t.min(1000);
        // Approximation: quick jump to 90% by t=300, then slow crawl to 1000
        if t < 300 {
            (t * 3) // reaches 900
        } else {
            900 + ((t - 300) * 100 / 700)
        }
    }
}

// ── Motion Definitions ────────────────────────────────────────────────────────
//
// Named motion sequences — these are the vocabulary of NovOS animation.
// Each definition describes WHAT the motion communicates.

pub struct MotionDef {
    pub name:     &'static str,
    pub duration: u64,    // milliseconds
    pub easing:   fn(u32) -> u32,
    pub intent:   &'static str,
}

/// Window open — "Door opens"
pub const WINDOW_OPEN: MotionDef = MotionDef {
    name:     "window_open",
    duration: timing::STANDARD,
    easing:   Easing::ease_out,
    intent:   "Panel arrives from slight below, fades in — luxury car door opening",
};

/// Window close — "Door closes"
pub const WINDOW_CLOSE: MotionDef = MotionDef {
    name:     "window_close",
    duration: 150, // slightly faster than open — closing feels decisive
    easing:   Easing::ease_in,
    intent:   "Panel retreats downward, fades out — soft mechanical close",
};

/// Notification arrive — "Alert lights"
pub const NOTIF_IN: MotionDef = MotionDef {
    name:     "notif_in",
    duration: timing::STANDARD,
    easing:   Easing::ease_out,
    intent:   "Slides in from right — like an instrument light activating",
};

/// Notification dismiss
pub const NOTIF_OUT: MotionDef = MotionDef {
    name:     "notif_out",
    duration: timing::FAST,
    easing:   Easing::ease_in,
    intent:   "Slides out right — indicator returning to off state",
};

/// Tab switch — "Gear shift"
pub const TAB_SWITCH: MotionDef = MotionDef {
    name:     "tab_switch",
    duration: timing::FAST,
    easing:   Easing::ease_in_out,
    intent:   "Content cross-fades — smooth gear engagement",
};

/// Progress fill — "Gauge sweep"
pub const GAUGE_SWEEP: MotionDef = MotionDef {
    name:     "gauge_sweep",
    duration: timing::SLOW,
    easing:   Easing::ease_out,
    intent:   "Needle sweeps to value — precision instrument reading",
};

/// Button press — "Switch click"
pub const BTN_PRESS: MotionDef = MotionDef {
    name:     "btn_press",
    duration: timing::MICRO,
    easing:   Easing::linear,
    intent:   "Instant state change — mechanical switch click",
};

/// Success confirmation — "Ignition fires"
pub const CONFIRM: MotionDef = MotionDef {
    name:     "confirm",
    duration: timing::STANDARD,
    easing:   Easing::spring,
    intent:   "Spring settle — engine successfully starting",
};

/// Boot gauge sweep — "Engine starting"
pub const BOOT_SWEEP: MotionDef = MotionDef {
    name:     "boot_sweep",
    duration: timing::CINEMATIC,
    easing:   Easing::ease_out,
    intent:   "Full tachometer sweep — system initialization complete",
};

/// Shutdown — "Engine shutting down"
pub const SHUTDOWN: MotionDef = MotionDef {
    name:     "shutdown",
    duration: timing::CINEMATIC,
    easing:   Easing::ease_in,
    intent:   "Needles return to zero — system gracefully stopping",
};

// ── Animation Runner ──────────────────────────────────────────────────────────
//
// Drives an animation using timer ticks.
// Calls a callback with the current eased value [0, 1000].

/// Animate a value from 0 to 1000 over `duration_ms` using the given easing.
/// `callback` receives eased_value in [0, 1000].
/// Blocks for the duration — used in single-threaded boot/transition contexts.
pub fn animate<F: Fn(u32)>(motion: &MotionDef, callback: F) {
    let steps = motion.duration / 16; // ~60fps
    if steps == 0 {
        callback(1000);
        return;
    }
    for i in 0..=steps {
        let t = ((i * 1000) / steps) as u32;
        let eased = (motion.easing)(t);
        callback(eased.min(1000));
        crate::speaker::wait(16);
    }
}

/// Lerp between two values using eased t [0, 1000]
pub fn lerp(from: i32, to: i32, t: u32) -> i32 {
    from + ((to - from) * t as i32) / 1000
}

/// Lerp between two u32 values
pub fn lerp_u32(from: u32, to: u32, t: u32) -> u32 {
    if to >= from {
        from + ((to - from) * t) / 1000
    } else {
        from - ((from - to) * t) / 1000
    }
}
