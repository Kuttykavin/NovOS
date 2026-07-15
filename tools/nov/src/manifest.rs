use std::fs;
use std::path::Path;
use std::io;

#[derive(Default, Debug)]
pub struct BuildManifest {
    pub kernel_version: String,
    pub schema_version: u32,
    pub kernel_sha256: String,
    pub iso_sha256: String,
    pub build_mode: String,
    pub timestamp: String,
    pub tool_version: String,
}

impl BuildManifest {
    pub fn load(path: &Path) -> Result<Self, io::Error> {
        let content = fs::read_to_string(path)?;
        let mut manifest = BuildManifest::default();
        
        for line in content.lines() {
            let line = line.trim();
            if line.contains("\"kernel_version\":") {
                manifest.kernel_version = line.split('"').nth(3).unwrap_or("").to_string();
            } else if line.contains("\"schema_version\":") {
                manifest.schema_version = line.split(':').nth(1).unwrap_or("0").trim().trim_end_matches(',').parse().unwrap_or(0);
            } else if line.contains("\"kernel_sha256\":") {
                manifest.kernel_sha256 = line.split('"').nth(3).unwrap_or("").to_string();
            } else if line.contains("\"iso_sha256\":") {
                manifest.iso_sha256 = line.split('"').nth(3).unwrap_or("").to_string();
            } else if line.contains("\"build_mode\":") {
                manifest.build_mode = line.split('"').nth(3).unwrap_or("").to_string();
            } else if line.contains("\"timestamp\":") {
                manifest.timestamp = line.split('"').nth(3).unwrap_or("").to_string();
            } else if line.contains("\"tool_version\":") {
                manifest.tool_version = line.split('"').nth(3).unwrap_or("").to_string();
            }
        }
        
        Ok(manifest)
    }

    pub fn save(&self, path: &Path) -> Result<(), io::Error> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = format!(r#"{{
  "kernel_version": "{}",
  "schema_version": {},
  "kernel_sha256": "{}",
  "iso_sha256": "{}",
  "build_mode": "{}",
  "timestamp": "{}",
  "tool_version": "{}"
}}"#,
            self.kernel_version,
            self.schema_version,
            self.kernel_sha256,
            self.iso_sha256,
            self.build_mode,
            self.timestamp,
            self.tool_version
        );
        fs::write(path, content)?;
        Ok(())
    }
}
