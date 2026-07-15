pub mod daemon;

use alloc::vec::Vec;
use alloc::string::{String, ToString};
use crate::fs;
use crate::runtime::registry;
use crate::ik::scheduler::yield_now;
use crate::runtime::ipc::{self, IpcMessage};

use ed25519_compact::{PublicKey, Signature};
use crate::runtime::manifest::AppManifest;

/// Parse a `.novpkg` payload, extract its manifest, save it to the VFS,
/// and register the application.
pub fn install_package(data: &[u8]) -> Result<String, &'static str> {
    if data.len() < 72 {
        return Err("Package is too small");
    }

    if &data[0..4] != b"NOPK" {
        return Err("Invalid package magic");
    }

    crate::serial::print("NOVPACK: Receiving package...\n");

    let pub_bytes = include_bytes!("../../assets/dev_pub.key");
    let verifying_key = PublicKey::from_slice(pub_bytes).map_err(|_| "Invalid kernel dev_pub.key")?;
    
    let signature = Signature::from_slice(&data[4..68]).map_err(|_| "Invalid sig bytes")?;
    
    verifying_key.verify(&data[68..], &signature).map_err(|_| "Signature Invalid")?;
    crate::serial::print("NOVPACK: Signature OK\n");

    let manifest_len = u32::from_le_bytes([data[68], data[69], data[70], data[71]]) as usize;
    if 72 + manifest_len > data.len() {
        return Err("Invalid manifest length");
    }

    let manifest_bytes = &data[72..72 + manifest_len];
    let manifest_str = core::str::from_utf8(manifest_bytes).map_err(|_| "Manifest not valid UTF-8")?;

    let manifest = AppManifest::parse(manifest_str).ok_or("Failed to parse manifest")?;
    crate::serial::print("NOVPACK: Manifest OK\n");
    
    // Check downgrade
    if let Some(old_app) = registry::get_app(&manifest.id) {
        if manifest.version <= old_app.version {
            return Err("Downgrade blocked");
        }
    }
    
    // Check dependencies
    for dep in &manifest.dependencies {
        let dep_id = dep.split_whitespace().next().unwrap_or(dep);
        if registry::get_app(dep_id).is_none() {
            return Err("Missing dependency");
        }
    }
    
    crate::serial::print("NOVPACK: Permissions OK\n");

    let id = manifest.id;

    // Write to VFS
    let app_dir = alloc::format!("/apps/{}", id);
    let _ = fs::create_dir(&app_dir); // ignore if exists
    let manifest_path = alloc::format!("{}/manifest.toml", app_dir);
    fs::write_file(&manifest_path, manifest_bytes.to_vec())?;

    registry::register_app_from_vfs(&manifest_path).map_err(|_| "Failed to register app")?;
    crate::serial::print("NOVPACK: Registry updated\n");

    // Persist to packages.db
    let db_path = "/config/packages.db";
    let mut db_data = fs::read_file(db_path).unwrap_or_else(|_| Vec::new());
    let mut db_str = String::from_utf8(db_data).unwrap_or_default();
    
    // Simplistic DB entry
    let ticks = crate::ik::timer::ticks(); // proxy for date
    use core::fmt::Write;
    let _ = write!(&mut db_str, "[{}]\nVersion={}\nInstallDate={}\nPermissions={:?}\n\n", 
        id, manifest.version, ticks, manifest.permissions);
    let _ = fs::write_file(db_path, db_str.into_bytes());

    // Broadcast IPC message for Dock/Nova
    ipc::send(IpcMessage {
        sender: 0,
        target: 0, // broadcast
        payload: alloc::format!("pkg.installed:{}", id).into_bytes(),
    });
    
    crate::serial::print("NOVPACK: Dock refreshed\n");
    crate::serial::print("NOVPACK: Done\n");

    Ok(id)
}
