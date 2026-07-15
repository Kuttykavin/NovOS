use alloc::string::String;
use alloc::vec::Vec;
use crate::runtime::manifest::AppManifest;
use spin::Mutex;
use alloc::collections::BTreeMap;

static APP_REGISTRY: Mutex<ApplicationRegistry> = Mutex::new(ApplicationRegistry::new());

pub struct ApplicationRegistry {
    apps: BTreeMap<String, AppManifest>,
}

impl ApplicationRegistry {
    pub const fn new() -> Self {
        Self {
            apps: BTreeMap::new(),
        }
    }

    pub fn register(&mut self, manifest: AppManifest) {
        use alloc::format;
        crate::serial::print(&format!("NovRuntime: Registered App '{}' ({})\n", manifest.name, manifest.id));
        self.apps.insert(manifest.id.clone(), manifest);
    }

    pub fn get(&self, id: &str) -> Option<AppManifest> {
        self.apps.get(id).cloned()
    }

    pub fn list_all(&self) -> Vec<AppManifest> {
        self.apps.values().cloned().collect()
    }
}

pub fn init() {
    let mut reg = APP_REGISTRY.lock();
    
    // Scan /apps for manifest.toml files
    if let Ok(apps) = crate::fs::read_dir("/apps") {
        for app_dir in apps {
            if app_dir.is_dir {
                let manifest_path = alloc::format!("/apps/{}/manifest.toml", app_dir.name);
                if let Ok(content) = crate::fs::read_file(&manifest_path) {
                    if let Ok(content_str) = core::str::from_utf8(&content) {
                        if let Some(manifest) = AppManifest::parse(content_str) {
                            reg.register(manifest);
                        }
                    }
                }
            }
        }
    }
}

pub fn get_app(id: &str) -> Option<AppManifest> {
    APP_REGISTRY.lock().get(id)
}

pub fn list_apps() -> Vec<AppManifest> {
    APP_REGISTRY.lock().list_all()
}

pub fn register_app_from_vfs(manifest_path: &str) -> Result<(), &'static str> {
    let content = crate::fs::read_file(manifest_path)?;
    let content_str = core::str::from_utf8(&content).map_err(|_| "Manifest is not valid UTF-8")?;
    if let Some(manifest) = AppManifest::parse(content_str) {
        APP_REGISTRY.lock().register(manifest);
        Ok(())
    } else {
        Err("Failed to parse manifest")
    }
}
