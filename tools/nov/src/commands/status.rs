use std::path::Path;
use std::process::Command;
use std::collections::HashMap;
use crate::manifest::BuildManifest;
use crate::utils;

pub fn run(os_root: &Path) {
    println!("NovOS Developer Environment\n");

    let manifest_path = os_root.join("build/manifest.json");
    let manifest = BuildManifest::load(&manifest_path).unwrap_or_default();

    // Kernel Info
    println!("Kernel:");
    println!("  Ignition Kernel");
    if manifest.build_mode.is_empty() {
        println!("  Build: Unknown");
    } else {
        println!("  Build: {}", manifest.build_mode);
    }
    
    let target_dir = if manifest.build_mode == "release" { "release" } else { "debug" };
    let elf_path = os_root.join(format!("target/x86_64-unknown-none/{}/novos", target_dir));
    let mut kernel_verified = false;
    if let Ok(hash) = utils::hash_file(&elf_path) {
        kernel_verified = hash == manifest.kernel_sha256 && !hash.is_empty();
    }
    println!("  SHA256: {}", if kernel_verified { "✓ Verified" } else { "✗ Unverified or Missing" });
    println!();

    // ISO Info
    println!("ISO:");
    println!("  novos.iso");
    let iso_path = os_root.join("novos.iso");
    let mut iso_verified = false;
    if let Ok(hash) = utils::hash_file(&iso_path) {
        iso_verified = hash == manifest.iso_sha256 && !hash.is_empty();
    }
    println!("  {}", if iso_verified { "✓ Verified" } else { "✗ Unverified or Missing" });
    println!();

    // VirtualBox Info
    println!("VirtualBox:");
    println!("  VM: NovOS_Dev");
    
    let output = Command::new("VBoxManage")
        .args(&["showvminfo", "NovOS_Dev", "--machinereadable"])
        .output();

    if let Ok(o) = output {
        if o.status.success() {
            let out_str = String::from_utf8_lossy(&o.stdout);
            let mut info = HashMap::new();
            for line in out_str.lines() {
                if let Some((k, v)) = line.split_once('=') {
                    info.insert(k.trim_matches('"'), v.trim_matches('"'));
                }
            }
            
            println!("  State: {}", info.get("VMState").unwrap_or(&"Unknown"));
            println!("  RAM: {} MB", info.get("memory").unwrap_or(&"Unknown"));
            println!("  Boot Order: {} -> {}", info.get("boot1").unwrap_or(&"Unknown"), info.get("boot2").unwrap_or(&"Unknown"));
            
            let iso_attached = info.get("IDE Controller-1-0").map(|v| v.ends_with("novos.iso")).unwrap_or(false);
            println!("  ISO Attached: {}", if iso_attached { "✓" } else { "✗" });
        } else {
            println!("  State: ✗ Not Found or Error");
        }
    } else {
        println!("  State: ✗ VBoxManage Failed");
    }
    println!();

    // CLI Info
    println!("Developer CLI:");
    println!("  nov v1.0.0");
}
