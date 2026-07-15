use std::path::Path;
use std::process::exit;
use crate::manifest::BuildManifest;
use crate::utils;

pub fn run(os_root: &Path, pkg_path: Option<&str>) {
    if let Some(pkg) = pkg_path {
        verify_package(os_root, pkg);
        return;
    }

    println!("=== NovOS Checksum Verification ===");
    let manifest_path = os_root.join("build/manifest.json");

    let manifest = BuildManifest::load(&manifest_path).unwrap_or_else(|_| {
        eprintln!("Error: Manifest not found at {}", manifest_path.display());
        exit(1);
    });

    let target_dir = if manifest.build_mode == "release" { "release" } else { "debug" };
    let elf_path = os_root.join(format!("target/x86_64-unknown-none/{}/novos", target_dir));
    let iso_path = os_root.join("novos.iso");

    let mut all_good = true;

    print!("Verifying ELF checksum... ");
    if let Ok(hash) = utils::hash_file(&elf_path) {
        if hash == manifest.kernel_sha256 {
            println!("OK");
        } else {
            println!("MISMATCH");
            all_good = false;
        }
    } else {
        println!("MISSING");
        all_good = false;
    }

    print!("Verifying ISO checksum... ");
    if let Ok(hash) = utils::hash_file(&iso_path) {
        if hash == manifest.iso_sha256 {
            println!("OK");
        } else {
            println!("MISMATCH");
            all_good = false;
        }
    } else {
        println!("MISSING");
        all_good = false;
    }

    println!("===================================");
    if all_good {
        println!("All checksums validated successfully.");
    } else {
        eprintln!("Verification failed! Build artifacts have been tampered with or are out of sync.");
        exit(1);
    }
}

fn verify_package(os_root: &Path, pkg_path_str: &str) {
    use std::fs;
    use ed25519_dalek::{Verifier, Signature, VerifyingKey};

    println!("=== NovOS Package Verification ===");
    let pkg_path = Path::new(pkg_path_str);
    let pkg_path = if pkg_path.exists() {
        pkg_path.to_path_buf()
    } else {
        os_root.join("packages").join(pkg_path_str)
    };

    if !pkg_path.exists() {
        eprintln!("Error: Package not found at {:?}", pkg_path);
        exit(1);
    }

    let data = fs::read(&pkg_path).expect("Failed to read package");
    if data.len() < 4 + 64 + 4 {
        eprintln!("Error: Package is too small or invalid");
        exit(1);
    }

    if &data[0..4] != b"NOPK" {
        eprintln!("Error: Invalid package magic bytes");
        exit(1);
    }

    let mut sig_bytes = [0u8; 64];
    sig_bytes.copy_from_slice(&data[4..68]);
    let signature = Signature::from_bytes(&sig_bytes);

    let signed_data = &data[68..];

    // Load developer public key
    let key_path = os_root.join(".kiro").join("developer.key");
    if !key_path.exists() {
        eprintln!("Error: Developer key not found, cannot verify signature");
        exit(1);
    }
    let key_bytes = fs::read(&key_path).expect("Failed to read key");
    let mut secret = [0u8; 32];
    secret.copy_from_slice(&key_bytes[..32]);
    let signing_key = ed25519_dalek::SigningKey::from_bytes(&secret);
    let verifying_key: VerifyingKey = (&signing_key).into();

    match verifying_key.verify(signed_data, &signature) {
        Ok(_) => println!("✅ Signature Valid"),
        Err(_) => {
            eprintln!("❌ Signature Verification FAILED");
            exit(1);
        }
    }

    let manifest_len = u32::from_le_bytes([data[68], data[69], data[70], data[71]]) as usize;
    if 72 + manifest_len > data.len() {
        eprintln!("Error: Invalid manifest length");
        exit(1);
    }

    let manifest_str = core::str::from_utf8(&data[72..72+manifest_len]).unwrap_or("<invalid utf8>");
    println!("\n--- Manifest ---\n{}\n----------------", manifest_str);
    println!("✅ Package {} is valid and verified.", pkg_path.display());
}
