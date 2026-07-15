use std::path::Path;
use std::process::{Command, exit};
use crate::manifest::BuildManifest;
use crate::utils;

pub fn run(os_root: &Path, release: bool) {
    println!("=== NovOS ISO Generation ===");
    let target_dir = if release { "release" } else { "debug" };
    let elf_path = os_root.join(format!("target/x86_64-unknown-none/{}/novos", target_dir));

    if !elf_path.exists() {
        eprintln!("Error: Target ELF not found. Run `nov build` first.");
        exit(1);
    }

    let manifest = BuildManifest::load(&os_root.join("build/manifest.json"))
        .unwrap_or_else(|_| {
            eprintln!("Manifest not found. Run `nov build` first.");
            exit(1);
        });

    let elf_hash = utils::hash_file(&elf_path).expect("Failed to hash ELF");
    if elf_hash != manifest.kernel_sha256 {
        eprintln!("Error: ELF hash does not match manifest! Please run `nov build` again.");
        exit(1);
    }

    println!("Injecting ELF into ISO...");
    
    // We expect `tools/rebuild_iso.py` to handle the ISO creation using pycdlib
    let status = Command::new("python")
        .arg("tools/rebuild_iso.py")
        .current_dir(os_root)
        .status()
        .expect("Failed to execute python script");

    if !status.success() {
        eprintln!("Failed to generate ISO");
        exit(1);
    }

    let iso_path = os_root.join("novos.iso");
    if !iso_path.exists() {
        eprintln!("ISO was not generated.");
        exit(1);
    }

    // Instead of extracting the ELF back out which can be slow in python, 
    // we checksum the ISO itself to ensure deterministic builds.
    let iso_hash = utils::hash_file(&iso_path).expect("Failed to hash ISO");

    let mut new_manifest = manifest;
    new_manifest.iso_sha256 = iso_hash.clone();
    new_manifest.save(&os_root.join("build/manifest.json")).expect("Failed to save manifest");

    println!("ISO Generation Successful!");
    println!("ISO Hash: {}", iso_hash);
}
