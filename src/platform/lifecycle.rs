//! Application Lifecycle Manager
//!
//! Every app goes through a defined lifecycle:
//!
//!   Registered → Launching → Running → Suspended → Resumed → Closing → Dead
//!
//! The ALM is responsible for:
//!   - Registering apps with their manifests
//!   - Launching apps (creating window, initializing state)
//!   - Suspending apps (minimized, background)
//!   - Resuming apps (brought to foreground)
//!   - Killing apps (user closes or crash)
//!   - Crash recovery (restart or log)
//!
//! Every state change publishes an event to the Event Bus.

use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::platform::manifest::{AppManifest, find as find_manifest};
use crate::platform::events::{self, EventKind};

// ── App Lifecycle State ───────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppState {
    Registered,  // known to the system, not launched
    Launching,   // being initialized
    Running,     // active, window visible
    Suspended,   // minimized / background
    Closing,     // being shut down cleanly
    Dead,        // terminated (success or crash)
    Crashed,     // terminated unexpectedly
}

impl AppState {
    pub fn label(&self) -> &'static str {
        match self {
            AppState::Registered => "Registered",
            AppState::Launching  => "Launching",
            AppState::Running    => "Running",
            AppState::Suspended  => "Suspended",
            AppState::Closing    => "Closing",
            AppState::Dead       => "Dead",
            AppState::Crashed    => "Crashed",
        }
    }
}

// ── App Entry ─────────────────────────────────────────────────────────────────

pub struct AppEntry {
    pub manifest:    &'static AppManifest,
    pub state:       AppState,
    pub win_id:      Option<crate::wm::WinId>,
    pub launch_tick: u64,
    pub crash_count: u32,
}

impl AppEntry {
    pub fn new(manifest: &'static AppManifest) -> Self {
        AppEntry {
            manifest,
            state:       AppState::Registered,
            win_id:      None,
            launch_tick: 0,
            crash_count: 0,
        }
    }

    pub fn is_running(&self) -> bool {
        self.state == AppState::Running || self.state == AppState::Suspended
    }
}

// ── Lifecycle Manager ─────────────────────────────────────────────────────────

pub struct LifecycleManager {
    apps: Vec<AppEntry>,
}

impl LifecycleManager {
    pub const fn new() -> Self {
        LifecycleManager { apps: Vec::new() }
    }

    /// Register all built-in apps at startup
    pub fn register_builtins(&mut self) {
        for manifest in crate::platform::manifest::ALL_MANIFESTS {
            if !self.apps.iter().any(|a| a.manifest.id == manifest.id) {
                self.apps.push(AppEntry::new(manifest));
                crate::serial::print("ALM: registered ");
                crate::serial::print(manifest.id);
                crate::serial::print("\n");
            }
        }
    }

    /// Launch an app by ID — opens its window and sets state
    pub fn launch(&mut self, app_id: &str) -> bool {
        let idx = match self.apps.iter().position(|a| a.manifest.id == app_id) {
            Some(i) => i,
            None => return false,
        };

        if self.apps[idx].is_running() {
            // Already running — just focus it
            if let Some(win_id) = self.apps[idx].win_id {
                crate::wm::focus(win_id);
                events::publish_data(EventKind::AppFocused, "alm", idx as u64);
            }
            return true;
        }

        self.apps[idx].state       = AppState::Launching;
        self.apps[idx].launch_tick = crate::timer::ticks();

        // Dispatch to the correct app module
        let launched = match app_id {
            "nov.navigator"   => { let _ = crate::apps::explorer::open(); true }
            "nov.settings"    => { let _ = crate::apps::settings::open();      true }
            "nov.terminal"    => { let _ = crate::apps::terminal::open();      true }
            "nov.monitor"     => { let _ = crate::apps::monitor::open();       true }
            _                 => false,
        };

        if launched {
            self.apps[idx].state = AppState::Running;
            events::publish_data(EventKind::AppLaunched, "alm", idx as u64);
            crate::serial::print("ALM: launched ");
            crate::serial::print(app_id);
            crate::serial::print("\n");
        } else {
            self.apps[idx].state = AppState::Dead;
        }

        launched
    }

    /// Close an app cleanly
    pub fn close(&mut self, app_id: &str) {
        if let Some(idx) = self.apps.iter().position(|a| a.manifest.id == app_id) {
            self.apps[idx].state = AppState::Closing;
            match app_id {
                "nov.navigator" => crate::apps::explorer::close(),
                "nov.settings" => crate::apps::settings::close(),
                "nov.terminal" => crate::apps::terminal::close(),
                "nov.monitor"  => crate::apps::monitor::close(),
                _ => {}
            }
            self.apps[idx].state  = AppState::Dead;
            self.apps[idx].win_id = None;
            events::publish_data(EventKind::AppClosed, "alm", idx as u64);
        }
    }

    /// Mark an app as crashed — log and attempt recovery
    pub fn report_crash(&mut self, app_id: &str) {
        if let Some(idx) = self.apps.iter().position(|a| a.manifest.id == app_id) {
            self.apps[idx].state       = AppState::Crashed;
            self.apps[idx].crash_count += 1;
            events::publish_data(EventKind::AppCrashed, "alm", idx as u64);

            crate::serial::print("ALM: CRASH ");
            crate::serial::print(app_id);
            crate::serial::print(" (count=");
            crate::serial::print(&alloc::format!("{})", self.apps[idx].crash_count));
            crate::serial::print("\n");

            // Auto-restart once (if first crash)
            if self.apps[idx].crash_count == 1 {
                crate::serial::print("ALM: attempting restart\n");
                self.apps[idx].state = AppState::Dead;
                self.launch(app_id);
            }
        }
    }

    /// Suspend an app (window minimized)
    pub fn suspend(&mut self, app_id: &str) {
        if let Some(e) = self.apps.iter_mut().find(|a| a.manifest.id == app_id) {
            if e.state == AppState::Running {
                e.state = AppState::Suspended;
            }
        }
    }

    /// Resume a suspended app
    pub fn resume(&mut self, app_id: &str) {
        if let Some(e) = self.apps.iter_mut().find(|a| a.manifest.id == app_id) {
            if e.state == AppState::Suspended {
                e.state = AppState::Running;
            }
        }
    }

    pub fn state_of(&self, app_id: &str) -> AppState {
        self.apps.iter()
            .find(|a| a.manifest.id == app_id)
            .map(|a| a.state)
            .unwrap_or(AppState::Dead)
    }

    pub fn is_running(&self, app_id: &str) -> bool {
        self.apps.iter()
            .find(|a| a.manifest.id == app_id)
            .map(|a| a.is_running())
            .unwrap_or(false)
    }

    /// Summary for System Monitor
    pub fn summary(&self) -> Vec<(String, AppState)> {
        self.apps.iter()
            .map(|a| (alloc::string::String::from(a.manifest.id), a.state))
            .collect()
    }
}

pub static ALM: Mutex<LifecycleManager> = Mutex::new(LifecycleManager::new());

// ── Public API ────────────────────────────────────────────────────────────────

pub fn init() {
    ALM.lock().register_builtins();
    crate::serial::print("Platform: Application Lifecycle Manager initialized\n");
}

pub fn launch(app_id: &str) -> bool {
    ALM.lock().launch(app_id)
}

pub fn close(app_id: &str) {
    ALM.lock().close(app_id);
}

pub fn is_running(app_id: &str) -> bool {
    ALM.lock().is_running(app_id)
}
