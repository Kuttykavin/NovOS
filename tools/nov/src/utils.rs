use std::path::{Path, PathBuf};
use std::env;
use std::fs;
use sha2::{Sha256, Digest};

pub fn find_os_root() -> Result<PathBuf, String> {
    let mut current = env::current_dir().map_err(|e| e.to_string())?;
    loop {
        if current.join("Cargo.toml").exists() && current.join("src").exists() {
            // Check if it's the `novos` root, not `tools/nov`
            let cargo_toml = fs::read_to_string(current.join("Cargo.toml")).unwrap_or_default();
            if cargo_toml.contains("name = \"novos\"") {
                return Ok(current);
            }
        }
        if !current.pop() {
            break;
        }
    }
    Err("Could not find NovOS root directory".into())
}

pub fn hash_file(path: &Path) -> Result<String, String> {
    let data = fs::read(path).map_err(|e| format!("Failed to read {}: {}", path.display(), e))?;
    let mut hasher = Sha256::new();
    hasher.update(&data);
    Ok(format!("{:x}", hasher.finalize()))
}
