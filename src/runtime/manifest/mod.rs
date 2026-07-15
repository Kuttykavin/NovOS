use alloc::string::String;
use alloc::vec::Vec;

#[derive(Debug, Clone)]
pub struct AppManifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub icon: String,
    pub entry_point: String,
    pub permissions: Vec<String>,
    pub dependencies: Vec<String>,
}

impl AppManifest {
    /// A very simple zero-allocation-friendly TOML parser specifically for our manifests.
    pub fn parse(toml_str: &str) -> Option<Self> {
        let mut id = String::new();
        let mut name = String::new();
        let mut version = String::new();
        let mut icon = String::new();
        let mut entry_point = String::new();
        let mut permissions = Vec::new();
        let mut dependencies = Vec::new();

        for line in toml_str.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with('[') {
                continue;
            }

            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();

                // Strip quotes from string values
                let value = if value.starts_with('"') && value.ends_with('"') {
                    &value[1..value.len() - 1]
                } else {
                    value
                };

                match key {
                    "id" => id = String::from(value),
                    "name" => name = String::from(value),
                    "version" => version = String::from(value),
                    "icon" => icon = String::from(value),
                    "entry_point" => entry_point = String::from(value),
                    "permissions" => {
                        // Parse array: ["fs.read", "net"]
                        let arr_str = value.trim_matches(|c| c == '[' || c == ']');
                        for item in arr_str.split(',') {
                            let item = item.trim();
                            if item.starts_with('"') && item.ends_with('"') {
                                permissions.push(String::from(&item[1..item.len() - 1]));
                            } else if !item.is_empty() {
                                permissions.push(String::from(item));
                            }
                        }
                    }
                    "dependencies" => {
                        let arr_str = value.trim_matches(|c| c == '[' || c == ']');
                        for item in arr_str.split(',') {
                            let item = item.trim();
                            if item.starts_with('"') && item.ends_with('"') {
                                dependencies.push(String::from(&item[1..item.len() - 1]));
                            } else if !item.is_empty() {
                                dependencies.push(String::from(item));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }

        if id.is_empty() || name.is_empty() || entry_point.is_empty() {
            return None; // Basic validation failed
        }

        Some(Self {
            id,
            name,
            version,
            icon,
            entry_point,
            permissions,
            dependencies,
        })
    }
}
