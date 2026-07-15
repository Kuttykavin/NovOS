//! NovOS Communication Layer (NCL)
//!
//! The single most important architectural principle in NovOS.
//!
//! Every string that reaches the user passes through the NCL.
//! The kernel, applications, AI, notifications, diagnostics, and file
//! explorer all produce output in neutral technical English.
//! The NCL translates that output into the user's selected experience level
//! before it ever reaches the screen.
//!
//! This means:
//!   - The underlying OS is IDENTICAL for all users
//!   - Only communication style changes
//!   - A Beginner and a Professional are using the EXACT same machine
//!
//! Architecture:
//!
//!   Kernel / Applications
//!         │
//!   NovOS Communication Layer (NCL)
//!         │
//!   ┌─────┼─────┐
//!   ▼     ▼     ▼
//!  BEG   ENT   PRO
//!         │
//!   Display to User

use spin::Mutex;
use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

// ── Experience Level ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ExperienceLevel {
    /// Friendly language. No abbreviations. Simple explanations.
    Beginner,
    /// Standard automotive terminology. No unnecessary explanations.
    Enthusiast,
    /// Workshop shorthand. Full abbreviations. Maximum density.
    Professional,
}

impl ExperienceLevel {
    pub fn name(&self) -> &'static str {
        match self {
            ExperienceLevel::Beginner     => "Beginner",
            ExperienceLevel::Enthusiast   => "Enthusiast",
            ExperienceLevel::Professional => "Professional",
        }
    }
}

pub static LEVEL: Mutex<ExperienceLevel> = Mutex::new(ExperienceLevel::Enthusiast);

pub fn set_level(level: ExperienceLevel) {
    *LEVEL.lock() = level;
    crate::serial::print("NCL: level set to ");
    crate::serial::print(level.name());
    crate::serial::print("\n");
}

pub fn current_level() -> ExperienceLevel {
    *LEVEL.lock()
}

// ── Term Dictionary ───────────────────────────────────────────────────────────
//
// Each entry: (neutral_key, beginner, enthusiast, professional)
// The neutral key is what code produces internally.
// The NCL replaces it transparently before display.

struct Term {
    key:          &'static str,
    beginner:     &'static str,
    enthusiast:   &'static str,
    professional: &'static str,
}

static TERMS: &[Term] = &[
    // Engine / Sensors
    Term { key: "ECU",      beginner: "Engine Computer",           enthusiast: "Engine Control Unit",       professional: "ECU"      },
    Term { key: "MAF",      beginner: "Engine Air Sensor",         enthusiast: "Mass Air Flow Sensor",      professional: "MAF"      },
    Term { key: "MAP",      beginner: "Pressure Sensor",           enthusiast: "Manifold Pressure Sensor",  professional: "MAP"      },
    Term { key: "ECT",      beginner: "Engine Temperature",        enthusiast: "Coolant Temperature",       professional: "ECT"      },
    Term { key: "IAT",      beginner: "Air Temperature",           enthusiast: "Intake Air Temperature",    professional: "IAT"      },
    Term { key: "TPS",      beginner: "Throttle Position",         enthusiast: "Throttle Position Sensor",  professional: "TPS"      },
    Term { key: "O2",       beginner: "Exhaust Sensor",            enthusiast: "Oxygen Sensor",             professional: "O2"       },
    Term { key: "AFR",      beginner: "Fuel Mix Ratio",            enthusiast: "Air/Fuel Ratio",            professional: "AFR"      },
    Term { key: "WGDC",     beginner: "Boost Control",             enthusiast: "Wastegate Duty Cycle",      professional: "WGDC"     },
    Term { key: "LTFT",     beginner: "Long Fuel Adjustment",      enthusiast: "Long Term Fuel Trim",       professional: "LTFT"     },
    Term { key: "STFT",     beginner: "Short Fuel Adjustment",     enthusiast: "Short Term Fuel Trim",      professional: "STFT"     },
    Term { key: "Lambda",   beginner: "Fuel Balance",              enthusiast: "Lambda",                    professional: "Lambda"   },
    Term { key: "Boost",    beginner: "Turbo Pressure",            enthusiast: "Boost Pressure",            professional: "Boost"    },
    Term { key: "VVT",      beginner: "Variable Valve Control",    enthusiast: "Variable Valve Timing",     professional: "VVT"      },

    // Diagnostic
    Term { key: "DTC",      beginner: "Car Problem Code",          enthusiast: "Diagnostic Trouble Code",   professional: "DTC"      },
    Term { key: "MIL",      beginner: "Engine Warning Light",      enthusiast: "Check Engine Light",        professional: "MIL"      },
    Term { key: "OBD",      beginner: "Car Diagnostic Port",       enthusiast: "OBD-II",                    professional: "OBD-II"   },
    Term { key: "CAN",      beginner: "Car Network",               enthusiast: "CAN Bus",                   professional: "CAN"      },
    Term { key: "PID",      beginner: "Sensor Reading ID",         enthusiast: "Parameter ID",              professional: "PID"      },
    Term { key: "Misfire",  beginner: "Engine Skip",               enthusiast: "Cylinder Misfire",          professional: "Misfire"  },

    // UI / Applications
    Term { key: "Terminal", beginner: "Workshop Console",          enthusiast: "Terminal",                  professional: "Terminal" },
    Term { key: "Settings", beginner: "Garage Settings",           enthusiast: "Settings",                  professional: "Settings" },
    Term { key: "Browser",  beginner: "Navigator",                 enthusiast: "Browser",                   professional: "Browser"  },
    Term { key: "Recycle Bin", beginner: "Scrapyard",              enthusiast: "Recycle Bin",               professional: "Scrapyard"},
    Term { key: "Files",    beginner: "Parts Bay",                 enthusiast: "Files",                     professional: "Files"    },
    Term { key: "Monitor",  beginner: "System Health",             enthusiast: "System Monitor",            professional: "Monitor"  },

    // System
    Term { key: "CPU",      beginner: "System Brain",              enthusiast: "Processor",                 professional: "CPU"      },
    Term { key: "RAM",      beginner: "Working Memory",            enthusiast: "RAM",                       professional: "RAM"      },
    Term { key: "Storage",  beginner: "Hard Drive",                enthusiast: "Storage",                   professional: "Storage"  },
    Term { key: "Process",  beginner: "Running Task",              enthusiast: "Process",                   professional: "Process"  },
    Term { key: "Kernel",   beginner: "System Core",               enthusiast: "Kernel",                    professional: "Kernel"   },
    Term { key: "Driver",   beginner: "Hardware Controller",       enthusiast: "Driver",                    professional: "Driver"   },
    Term { key: "Network",  beginner: "Internet Connection",       enthusiast: "Network",                   professional: "NIC"      },
    Term { key: "Memory",   beginner: "Working Memory",            enthusiast: "Memory",                    professional: "MEM"      },
];

// ── NCL Translation Engine ────────────────────────────────────────────────────

/// Translate a string through the NCL.
/// Replaces all known technical terms with level-appropriate language.
pub fn translate(input: &str) -> String {
    let level = *LEVEL.lock();
    let mut result = String::from(input);

    for term in TERMS {
        let replacement = match level {
            ExperienceLevel::Beginner     => term.beginner,
            ExperienceLevel::Enthusiast   => term.enthusiast,
            ExperienceLevel::Professional => term.professional,
        };
        // Only replace if they actually differ (avoid unnecessary allocations)
        if term.key != replacement {
            result = str_replace_all(&result, term.key, replacement);
        }
    }

    result
}

/// Translate a single known key directly.
pub fn term(key: &'static str) -> &'static str {
    let level = *LEVEL.lock();
    for t in TERMS {
        if t.key == key {
            return match level {
                ExperienceLevel::Beginner     => t.beginner,
                ExperienceLevel::Enthusiast   => t.enthusiast,
                ExperienceLevel::Professional => t.professional,
            };
        }
    }
    key // unknown term — return as-is
}

/// Simple string replace (no std available)
fn str_replace_all(input: &str, from: &str, to: &str) -> String {
    if from.is_empty() { return String::from(input); }
    let mut result = String::new();
    let mut rest = input;
    while let Some(idx) = rest.find(from) {
        result.push_str(&rest[..idx]);
        result.push_str(to);
        rest = &rest[idx + from.len()..];
    }
    result.push_str(rest);
    result
}

// ── Notification System ───────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum NotifPriority {
    Info,
    Warning,
    Critical,
}

#[derive(Clone)]
pub struct Notification {
    pub message:  String,
    pub priority: NotifPriority,
    pub tick:     u64,
}

pub static NOTIFICATIONS: Mutex<NotifQueue> = Mutex::new(NotifQueue::new());

pub struct NotifQueue {
    items: [Option<Notification>; 8],
    head:  usize,
    count: usize,
}

impl NotifQueue {
    pub const fn new() -> Self {
        NotifQueue {
            items: [None, None, None, None, None, None, None, None],
            head:  0,
            count: 0,
        }
    }

    pub fn push(&mut self, msg: &str, priority: NotifPriority) {
        let translated = translate(msg);
        let n = Notification {
            message:  translated,
            priority,
            tick:     crate::timer::ticks(),
        };
        let idx = (self.head + self.count) % 8;
        if self.count < 8 {
            self.items[idx] = Some(n);
            self.count += 1;
        } else {
            // Overwrite oldest
            self.items[self.head] = Some(n);
            self.head = (self.head + 1) % 8;
        }
    }

    pub fn pop(&mut self) -> Option<Notification> {
        if self.count == 0 { return None; }
        let n = self.items[self.head].take();
        self.head  = (self.head + 1) % 8;
        self.count -= 1;
        n
    }

    pub fn peek_latest(&self) -> Option<&Notification> {
        if self.count == 0 { return None; }
        let idx = (self.head + self.count - 1) % 8;
        self.items[idx].as_ref()
    }
}

/// Push a notification — automatically translated through NCL
pub fn notify(msg: &str, priority: NotifPriority) {
    NOTIFICATIONS.lock().push(msg, priority);
}

pub fn notify_info(msg: &str)     { notify(msg, NotifPriority::Info); }
pub fn notify_warn(msg: &str)     { notify(msg, NotifPriority::Warning); }
pub fn notify_critical(msg: &str) { notify(msg, NotifPriority::Critical); }

// ── NCL Prefix tags (used by AI and shell responses) ─────────────────────────
//
// Instead of hardcoding "NOV:" everywhere, the NCL provides
// a consistent response prefix matching experience level.

pub fn response_prefix() -> &'static str {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner     => "NOV",
        ExperienceLevel::Enthusiast   => "NOV",
        ExperienceLevel::Professional => "NOV",
    }
}

/// Format a system message through NCL
pub fn msg(text: &str) -> String {
    format!("{}: {}", response_prefix(), translate(text))
}

/// Format a warning through NCL
pub fn warn(text: &str) -> String {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner     => format!("NOV: ⚠  Heads up — {}", translate(text)),
        ExperienceLevel::Enthusiast   => format!("NOV: Warning — {}", translate(text)),
        ExperienceLevel::Professional => format!("NOV: WARN {}", translate(text)),
    }
}

/// Format an error through NCL
pub fn err(text: &str) -> String {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner     => format!("NOV: Something went wrong — {}", translate(text)),
        ExperienceLevel::Enthusiast   => format!("NOV: Error — {}", translate(text)),
        ExperienceLevel::Professional => format!("NOV: ERR {}", translate(text)),
    }
}

/// Format a success through NCL
pub fn ok(text: &str) -> String {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner     => format!("NOV: Done! {}", translate(text)),
        ExperienceLevel::Enthusiast   => format!("NOV: {}", translate(text)),
        ExperienceLevel::Professional => format!("NOV: OK {}", translate(text)),
    }
}

// ── First Boot Experience Level Selection ────────────────────────────────────

/// Returns the first-boot prompt strings — already themed
pub fn first_boot_prompt() -> [&'static str; 6] {
    [
        "Welcome to NovOS.",
        "Before we start — which best describes you?",
        "  1. Beginner     — I'm learning about cars",
        "  2. Enthusiast   — I know my way around an engine",
        "  3. Professional — Workshop / tuning / engineering",
        "Select 1, 2, or 3:",
    ]
}

pub fn apply_first_boot_selection(choice: u8) {
    match choice {
        1 => set_level(ExperienceLevel::Beginner),
        2 => set_level(ExperienceLevel::Enthusiast),
        3 => set_level(ExperienceLevel::Professional),
        _ => set_level(ExperienceLevel::Enthusiast),
    }
    // Save to VFS config
    let name = match choice {
        1 => "beginner",
        3 => "professional",
        _ => "enthusiast",
    };
    let _ = crate::fs::write_file("/config/ncl_level.txt", name.as_bytes().to_vec());
    notify_info(&format!("Experience level set to {}.", current_level().name()));
}

/// Load NCL level from config file (called at boot)
pub fn load_from_config() {
    if let Ok(bytes) = crate::fs::read_file("/config/ncl_level.txt") {
        if let Ok(s) = core::str::from_utf8(&bytes) {
            match s.trim() {
                "beginner"     => set_level(ExperienceLevel::Beginner),
                "professional" => set_level(ExperienceLevel::Professional),
                _              => set_level(ExperienceLevel::Enthusiast),
            }
        }
    }
}

// ── UI Application Names (NCL-translated) ────────────────────────────────────

pub struct AppNames {
    pub terminal:    &'static str,
    pub browser:     &'static str,
    pub files:       &'static str,
    pub settings:    &'static str,
    pub monitor:     &'static str,
    pub recycle_bin: &'static str,
    pub editor:      &'static str,
    pub music:       &'static str,
}

pub fn app_names() -> AppNames {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner => AppNames {
            terminal:    "Workshop Console",
            browser:     "Navigator",
            files:       "Parts Bay",
            settings:    "Garage Settings",
            monitor:     "System Health",
            recycle_bin: "Scrapyard",
            editor:      "Blueprint Editor",
            music:       "Sound System",
        },
        ExperienceLevel::Enthusiast => AppNames {
            terminal:    "Terminal",
            browser:     "Navigator",
            files:       "Files",
            settings:    "Settings",
            monitor:     "System Monitor",
            recycle_bin: "Scrapyard",
            editor:      "Editor",
            music:       "Media Player",
        },
        ExperienceLevel::Professional => AppNames {
            terminal:    "Terminal",
            browser:     "Browser",
            files:       "Files",
            settings:    "Settings",
            monitor:     "Monitor",
            recycle_bin: "Trash",
            editor:      "Editor",
            music:       "Media",
        },
    }
}

// ── Dashboard Labels (NCL-translated) ────────────────────────────────────────

pub struct DashLabels {
    pub rpm:    &'static str,
    pub speed:  &'static str,
    pub boost:  &'static str,
    pub temp:   &'static str,
    pub fuel:   &'static str,
    pub cel:    &'static str,
    pub oil:    &'static str,
    pub batt:   &'static str,
}

pub fn dash_labels() -> DashLabels {
    match *LEVEL.lock() {
        ExperienceLevel::Beginner => DashLabels {
            rpm:   "Engine Speed",
            speed: "Speed",
            boost: "Turbo Pressure",
            temp:  "Engine Temp",
            fuel:  "Fuel Level",
            cel:   "Engine Warning",
            oil:   "Oil Warning",
            batt:  "Battery",
        },
        ExperienceLevel::Enthusiast => DashLabels {
            rpm:   "RPM",
            speed: "MPH",
            boost: "Boost",
            temp:  "Coolant °C",
            fuel:  "Fuel",
            cel:   "CEL",
            oil:   "OIL",
            batt:  "BATT",
        },
        ExperienceLevel::Professional => DashLabels {
            rpm:   "RPM",
            speed: "MPH",
            boost: "Boost PSI",
            temp:  "ECT °C",
            fuel:  "Fuel %",
            cel:   "MIL",
            oil:   "OIL",
            batt:  "BATT",
        },
    }
}

// ── Init ──────────────────────────────────────────────────────────────────────

pub fn init() {
    crate::serial::print("NCL: NovOS Communication Layer initialized\n");
    crate::serial::print("NCL: level=");
    crate::serial::print(current_level().name());
    crate::serial::print("\n");
}
