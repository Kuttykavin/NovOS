use alloc::string::String;
use alloc::collections::BTreeSet;
use spin::Mutex;

static PERMISSION_MANAGER: Mutex<PermissionManager> = Mutex::new(PermissionManager::new());

pub struct PermissionManager {
    // Maps Process ID (or App ID) to a set of granted capability strings
    granted_capabilities: BTreeSet<(u64, String)>,
}

impl PermissionManager {
    pub const fn new() -> Self {
        Self {
            granted_capabilities: BTreeSet::new(),
        }
    }

    pub fn grant(&mut self, pid: u64, capability: &str) {
        self.granted_capabilities.insert((pid, String::from(capability)));
    }

    pub fn check(&self, pid: u64, capability: &str) -> bool {
        self.granted_capabilities.contains(&(pid, String::from(capability)))
    }
}

pub fn init() {
    // Basic initialization
}

/// Check if a process has a specific permission
pub fn check_permission(pid: u64, capability: &str) -> bool {
    let result = PERMISSION_MANAGER.lock().check(pid, capability);
    if !result {
        crate::runtime::metrics::METRICS.inc_permission_denials();
    }
    result
}

/// Grant a permission to a process (called by NovRuntime during app launch based on manifest)
pub fn grant_permission(pid: u64, capability: &str) {
    PERMISSION_MANAGER.lock().grant(pid, capability);
}
