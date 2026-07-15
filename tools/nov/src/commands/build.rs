use std::path::Path;
use std::process::{Command, exit};
use chrono::Local;
use crate::manifest::BuildManifest;
use crate::utils;

pub fn run(os_root: &Path, release: bool) {
    println!("=== NovOS Build ===");
    let mut cmd = Command::new("cargo");
    cmd.arg("build")
       .arg("-Z").arg("build-std=core,alloc,compiler_builtins")
       .arg("-Z").arg("build-std-features=compiler-builtins-mem")
       .current_dir(os_root);
    if release {
        cmd.arg("--release");
    }

    let status = cmd.status().expect("Failed to execute cargo build");
    if !status.success() {
        eprintln!("Build failed!");
        exit(1);
    }

    let target_dir = if release { "release" } else { "debug" };
    let elf_path = os_root.join(format!("target/x86_64-unknown-none/{}/novos", target_dir));

    if !elf_path.exists() {
        eprintln!("Error: Target ELF not found at {}", elf_path.display());
        exit(1);
    }

    let elf_hash = utils::hash_file(&elf_path).expect("Failed to hash ELF");
    
    let mut manifest = BuildManifest::load(&os_root.join("build/manifest.json")).unwrap_or_default();
    manifest.kernel_version = "0.10.0".to_string();
    manifest.schema_version = 1;
    manifest.kernel_sha256 = elf_hash.clone();
    manifest.build_mode = if release { "release".to_string() } else { "debug".to_string() };
    manifest.timestamp = Local::now().to_rfc3339();
    manifest.tool_version = "nov 1.0".to_string();
    
    manifest.save(&os_root.join("build/manifest.json")).expect("Failed to save manifest");

    println!("Build successful!");
    println!("ELF Hash: {}", elf_hash);
}
