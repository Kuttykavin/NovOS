//! NovOS Permission System
//!
//! Every app declares what it needs.
//! The OS grants or denies each permission.
//! Users can review and revoke permissions at any time (in Settings).
//!
//! Design philosophy:
//!   - Permissions are per-app, not per-file
//!   - Default: deny everything not declared
//!   - System apps (nov.*) auto-approved
//!   - Third-party apps prompt on first use
//!   - Permission grants persist in /config/permissions/

use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;

// ── Permission Types ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Permission {
    // Filesystem
    FileSystemRead,
    FileSystemWrite,

    // System
    SystemSettings,
    SystemInfo,
    ProcessControl,

    // UI
    Theme,
    Audio,
    Notifications,
    Clipboard,

    // Automotive (NovOS unique)
    Garage,          // read/write garage database
    OBD,             // connect to OBD-II adapters
    Telemetry,       // access vehicle telemetry data
    ECU,             // ECU tuning read/write

    // Network
    Network,
    Bluetooth,

    // Media
    Camera,
    Microphone,

    // Developer
    KernelDebug,     // only available in developer mode
}

impl Permission {
    pub fn name(&self) -> &'static str {
        match self {
            Permission::FileSystemRead  => "File System (Read)",
            Permission::FileSystemWrite => "File System (Write)",
            Permission::SystemSettings  => "System Settings",
            Permission::SystemInfo      => "System Information",
            Permission::ProcessControl  => "Process Control",
            Permission::Theme           => "Theme & Appearance",
            Permission::Audio           => "Audio",
            Permission::Notifications   => "Notifications",
            Permission::Clipboard       => "Clipboard",
            Permission::Garage          => "Garage Database",
            Permission::OBD             => "OBD-II Diagnostics",
            Permission::Telemetry       => "Vehicle Telemetry",
            Permission::ECU             => "ECU Tuning",
            Permission::Network         => "Network",
            Permission::Bluetooth       => "Bluetooth",
            Permission::Camera          => "Camera",
            Permission::Microphone      => "Microphone",
            Permission::KernelDebug     => "Kernel Debug (Developer)",
        }
    }

    /// Is this permission sensitive (requires explicit user approval)?
    pub fn is_sensitive(&self) -> bool {
        matches!(self,
            Permission::OBD
            | Permission::ECU
            | Permission::Telemetry
            | Permission::Microphone
            | Permission::Camera
            | Permission::KernelDebug
            | Permission::ProcessControl
        )
    }
}

// ── Permission Grant ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct PermissionGrant {
    pub app_id:     String,
    pub permission: Permission,
    pub granted:    bool,
}

// ── Permission Manager ────────────────────────────────────────────────────────

pub struct PermissionManager {
    grants: Vec<PermissionGrant>,
}

impl PermissionManager {
    pub const fn new() -> Self {
        PermissionManager { grants: Vec::new() }
    }

    /// Check if an app has a specific permission granted
    pub fn has(&self, app_id: &str, perm: Permission) -> bool {
        // System apps (nov.*) always have permissions they declared
        if app_id.starts_with("nov.") {
            return true;
        }
        self.grants.iter().any(|g| {
            g.app_id == app_id && g.permission == perm && g.granted
        })
    }

    /// Grant a permission to an app
    pub fn grant(&mut self, app_id: &str, perm: Permission) {
        // Remove existing entry if any
        self.grants.retain(|g| !(g.app_id == app_id && g.permission == perm));
        self.grants.push(PermissionGrant {
            app_id:     String::from(app_id),
            permission: perm,
            granted:    true,
        });
        self.persist(app_id, perm, true);
    }

    /// Revoke a permission from an app
    pub fn revoke(&mut self, app_id: &str, perm: Permission) {
        for g in self.grants.iter_mut() {
            if g.app_id == app_id && g.permission == perm {
                g.granted = false;
            }
        }
        self.persist(app_id, perm, false);
    }

    /// Get all permissions for an app
    pub fn app_permissions(&self, app_id: &str) -> Vec<(Permission, bool)> {
        // For system apps, return all declared permissions as granted
        if let Some(manifest) = crate::platform::manifest::find(app_id) {
            return manifest.permissions.iter()
                .map(|p| (*p, true))
                .collect();
        }
        self.grants.iter()
            .filter(|g| g.app_id == app_id)
            .map(|g| (g.permission, g.granted))
            .collect()
    }

    /// Auto-grant all permissions for a system app (nov.*)
    pub fn auto_grant_system(&mut self, manifest: &crate::platform::manifest::AppManifest) {
        if !manifest.id.starts_with("nov.") { return; }
        for perm in manifest.permissions {
            self.grant(manifest.id, *perm);
        }
    }

    fn persist(&self, app_id: &str, perm: Permission, granted: bool) {
        use alloc::format;
        let path = format!("/config/permissions/{}.txt", app_id);
        // Simple format: one "PERM:granted" per line
        let mut content = alloc::string::String::new();
        for g in &self.grants {
            if g.app_id == app_id {
                content.push_str(&format!("{}:{}\n",
                    g.permission.name(),
                    if g.granted { "1" } else { "0" }));
            }
        }
        let _ = crate::fs::write_file(&path, content.into_bytes());
    }
}

pub static PERMISSIONS: Mutex<PermissionManager> = Mutex::new(PermissionManager::new());

/// Quick check — used by syscall layer and services
pub fn check(app_id: &str, perm: Permission) -> bool {
    PERMISSIONS.lock().has(app_id, perm)
}

pub fn init() {
    // Create permissions directory
    let _ = crate::fs::create_dir("/config/permissions");

    // Auto-grant all system app permissions
    for manifest in crate::platform::manifest::ALL_MANIFESTS {
        PERMISSIONS.lock().auto_grant_system(manifest);
    }

    crate::serial::print("Platform: Permission Manager initialized\n");
}
