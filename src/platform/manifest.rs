//! App Manifest System
//!
//! Every NovOS application declares itself through a manifest.
//! The OS reads this manifest to know exactly what it's running.
//!
//! Manifest fields:
//!   id          — Reverse-domain unique identifier  (e.g. "nov.settings")
//!   name        — Display name (goes through ALE)
//!   version     — Semantic version
//!   ndl_version — Minimum NDL version required
//!   os_version  — Minimum NovOS version required
//!   permissions — What the app needs access to
//!   category    — App Store category
//!   author      — Developer identity
//!
//! Example (conceptual TOML equivalent in code):
//!
//!   AppManifest {
//!       id: "nov.garage",
//!       name: "Garage",
//!       version: (1, 0, 0),
//!       ndl_version: (1, 0),
//!       permissions: &[Permission::Garage, Permission::OBD, Permission::Notifications],
//!       category: AppCategory::Automotive,
//!       author: "NovOS",
//!   }

use alloc::string::String;
use super::permissions::Permission;

// ── App Category ──────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum AppCategory {
    System,       // OS-level apps (Settings, Terminal, File Explorer)
    Automotive,   // Core automotive apps (Garage, Diagnostics, OBD)
    Productivity, // Daily use (Calculator, Calendar, Notes)
    Media,        // Music, Photos, Video
    Developer,    // Terminal, IDE, Inspector
    Community,    // NovStore, social
}

// ── App Manifest ──────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct AppManifest {
    pub id:          &'static str,   // "nov.settings"
    pub name:        &'static str,   // "Settings" (ALE translates display)
    pub version:     (u32, u32, u32),
    pub ndl_version: (u32, u32),     // minimum NDL required
    pub os_version:  (u32, u32),     // minimum NovOS required
    pub permissions: &'static [Permission],
    pub category:    AppCategory,
    pub author:      &'static str,
    pub description: &'static str,
}

impl AppManifest {
    /// Check if this app is compatible with the current OS/NDL version
    pub fn is_compatible(&self) -> bool {
        use crate::ndl::principles::{NDL_VERSION_MAJOR, NDL_VERSION_MINOR};
        let ndl_ok = NDL_VERSION_MAJOR > self.ndl_version.0
            || (NDL_VERSION_MAJOR == self.ndl_version.0
                && NDL_VERSION_MINOR >= self.ndl_version.1);
        ndl_ok // OS version check would go here too
    }
}

// ── Built-in App Manifests ────────────────────────────────────────────────────
//
// Every first-party NovOS app has a manifest.
// Third-party apps will have manifests embedded in their .novapp packages.

pub const MANIFEST_FILE_EXPLORER: AppManifest = AppManifest {
    id:          "nov.files",
    name:        "Files",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::FileSystemRead,
        Permission::FileSystemWrite,
        Permission::Notifications,
    ],
    category:    AppCategory::System,
    author:      "NovOS",
    description: "Browse and manage your files.",
};

pub const MANIFEST_SETTINGS: AppManifest = AppManifest {
    id:          "nov.settings",
    name:        "Settings",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::SystemSettings,
        Permission::Theme,
        Permission::Audio,
        Permission::Notifications,
    ],
    category:    AppCategory::System,
    author:      "NovOS",
    description: "Configure your NovOS experience.",
};

pub const MANIFEST_TERMINAL: AppManifest = AppManifest {
    id:          "nov.terminal",
    name:        "Terminal",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::FileSystemRead,
        Permission::FileSystemWrite,
        Permission::Network,
        Permission::SystemSettings,
        Permission::ProcessControl,
    ],
    category:    AppCategory::Developer,
    author:      "NovOS",
    description: "System terminal with full shell access.",
};

pub const MANIFEST_MONITOR: AppManifest = AppManifest {
    id:          "nov.monitor",
    name:        "System Monitor",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::ProcessControl,
        Permission::SystemInfo,
    ],
    category:    AppCategory::System,
    author:      "NovOS",
    description: "Monitor system performance and processes.",
};

pub const MANIFEST_GARAGE: AppManifest = AppManifest {
    id:          "nov.garage",
    name:        "Garage",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::Garage,
        Permission::OBD,
        Permission::Notifications,
        Permission::FileSystemRead,
        Permission::FileSystemWrite,
    ],
    category:    AppCategory::Automotive,
    author:      "NovOS",
    description: "Your digital garage — manage all your vehicles.",
};

pub const MANIFEST_DIAGNOSTICS: AppManifest = AppManifest {
    id:          "nov.diagnostics",
    name:        "Diagnostics",
    version:     (1, 0, 0),
    ndl_version: (1, 0),
    os_version:  (0, 3),
    permissions: &[
        Permission::OBD,
        Permission::Garage,
        Permission::Notifications,
    ],
    category:    AppCategory::Automotive,
    author:      "NovOS",
    description: "Read and clear diagnostic trouble codes via OBD-II.",
};

/// All built-in manifests — the OS app registry
pub const ALL_MANIFESTS: &[&AppManifest] = &[
    &MANIFEST_FILE_EXPLORER,
    &MANIFEST_SETTINGS,
    &MANIFEST_TERMINAL,
    &MANIFEST_MONITOR,
    &MANIFEST_GARAGE,
    &MANIFEST_DIAGNOSTICS,
];

/// Look up a manifest by app ID
pub fn find(id: &str) -> Option<&'static AppManifest> {
    ALL_MANIFESTS.iter().find(|m| m.id == id).copied()
}
