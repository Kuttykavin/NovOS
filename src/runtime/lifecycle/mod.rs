use alloc::string::String;
use alloc::collections::BTreeMap;
use spin::Mutex;
use crate::runtime::permissions;

pub mod result;
pub use result::{AppResult, RuntimeError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Loading,
    Running,
    Suspended,
    Terminated,
    Crashed,
}

pub struct AppInstance {
    pub pid: u64,
    pub app_id: String,
    pub state: AppState,
}

static LIFECYCLE_MANAGER: Mutex<LifecycleManager> = Mutex::new(LifecycleManager::new());

pub struct LifecycleManager {
    instances: BTreeMap<u64, AppInstance>,
    next_pid: u64,
}

impl LifecycleManager {
    pub const fn new() -> Self {
        Self {
            instances: BTreeMap::new(),
            next_pid: 1000,
        }
    }

    pub fn launch(&mut self, app_id: &str) -> Result<u64, &'static str> {
        let manifest = crate::runtime::registry::get_app(app_id)
            .ok_or("Application not found in registry")?;
        
        let pid = self.next_pid;
        self.next_pid += 1;

        // Grant permissions based on manifest
        for perm in &manifest.permissions {
            permissions::grant_permission(pid, perm);
        }

        let start_ticks = crate::ik::timer::ticks();

        // Dispatch to the correct app module based on entry_point
        let launched = match manifest.entry_point.as_str() {
            "bin/navigator" => crate::apps::explorer::open(),
            "bin/settings"  => crate::apps::settings::open(),
            "bin/terminal"  => crate::apps::terminal::open(),
            "bin/monitor"   => crate::apps::monitor::open(),
            _ => Err(RuntimeError::Unknown),
        };

        let end_ticks = crate::ik::timer::ticks();
        let launch_ms = (end_ticks.saturating_sub(start_ticks)) * 10;
        crate::runtime::metrics::METRICS.record_launch_time(launch_ms);

        if let Err(e) = launched {
            crate::runtime::metrics::METRICS.inc_apps_crashed();
            use alloc::format;
            crate::serial::print(&format!("NovRuntime: App crash '{}' -> {:?}\n", app_id, e));
            self.instances.insert(pid, AppInstance { pid, app_id: String::from(app_id), state: AppState::Crashed });
            return Err("App crashed on launch");
        } else {
            crate::runtime::metrics::METRICS.inc_apps_launched();
            self.instances.insert(pid, AppInstance { pid, app_id: String::from(app_id), state: AppState::Running });
        }

        use alloc::format;
        crate::serial::print(&format!("NovRuntime: Launched '{}' (PID {})\n", app_id, pid));
        Ok(pid)
    }

    pub fn suspend(&mut self, pid: u64) {
        if let Some(inst) = self.instances.get_mut(&pid) {
            if inst.state == AppState::Running {
                inst.state = AppState::Suspended;
                use alloc::format;
                crate::serial::print(&format!("NovRuntime: Suspended PID {}\n", pid));
            }
        }
    }

    pub fn resume(&mut self, pid: u64) {
        if let Some(inst) = self.instances.get_mut(&pid) {
            if inst.state == AppState::Suspended {
                inst.state = AppState::Running;
                use alloc::format;
                crate::serial::print(&format!("NovRuntime: Resumed PID {}\n", pid));
            }
        }
    }

    pub fn terminate(&mut self, pid: u64) {
        if let Some(inst) = self.instances.get_mut(&pid) {
            inst.state = AppState::Terminated;
            use alloc::format;
            crate::serial::print(&format!("NovRuntime: Terminated PID {}\n", pid));
        }
    }

    pub fn report_crash(&mut self, pid: u64) {
        if let Some(inst) = self.instances.get_mut(&pid) {
            crate::runtime::metrics::METRICS.inc_apps_crashed();
            inst.state = AppState::Crashed;
            use alloc::format;
            crate::serial::print(&format!("NovRuntime: CRASH DETECTED for PID {}\n", pid));
            // Here we would invoke crash recovery hooks (e.g. notify Window Manager to show a crash dialog)
        }
    }
}

pub fn init() {
    // Lifecycle initialization
}

pub fn launch_app(app_id: &str) -> Result<u64, &'static str> {
    LIFECYCLE_MANAGER.lock().launch(app_id)
}
