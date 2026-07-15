use std::path::Path;
use std::fs;
use std::process::exit;
use ed25519_dalek::{SigningKey, Signer, Signature};
use rand_core::OsRng;
use std::io::Write;

const MAGIC: &[u8; 4] = b"NOPK";

pub fn run(os_root: &Path, app_dir_str: &str) {
    let app_dir = Path::new(app_dir_str);
    if !app_dir.exists() {
        let alt = os_root.join("src").join("apps").join(app_dir_str);
        if alt.exists() {
            return do_pack(os_root, &alt);
        }
        eprintln!("Error: app directory '{}' not found", app_dir_str);
        exit(1);
    }
    do_pack(os_root, app_dir);
}

fn do_pack(os_root: &Path, app_dir: &Path) {
    println!("Packaging {:?}...", app_dir);
    
    let manifest_path = app_dir.join("manifest.toml");
    if !manifest_path.exists() {
        eprintln!("Error: manifest.toml not found in {:?}", app_dir);
        exit(1);
    }

    let manifest_data = fs::read(&manifest_path).expect("Failed to read manifest");

    let key_path = os_root.join(".kiro").join("developer.key");
    let signing_key = if key_path.exists() {
        let key_bytes = fs::read(&key_path).expect("Failed to read developer key");
        if key_bytes.len() != 32 {
            eprintln!("Error: Invalid developer key length");
            exit(1);
        }
        let mut secret = [0u8; 32];
        secret.copy_from_slice(&key_bytes[..32]);
        SigningKey::from_bytes(&secret)
    } else {
        println!("Generating new developer keypair...");
        fs::create_dir_all(key_path.parent().unwrap()).ok();
        let key = SigningKey::generate(&mut OsRng);
        fs::write(&key_path, key.to_bytes()).expect("Failed to save developer key");
        key
    };

    // Ensure public key is available for kernel embedding
    let pub_key_path = os_root.join("src/assets/dev_pub.key");
    let verifying_key: ed25519_dalek::VerifyingKey = (&signing_key).into();
    fs::create_dir_all(pub_key_path.parent().unwrap()).ok();
    fs::write(&pub_key_path, verifying_key.to_bytes()).expect("Failed to write dev_pub.key");

    // For now, payload is empty (we just package the manifest). 
    // Later we can compress assets into a tarball.
    let payload = Vec::new();

    // Prepare data to sign: [Manifest Len][Manifest][Payload Len][Payload]
    let mut data_to_sign = Vec::new();
    data_to_sign.extend_from_slice(&(manifest_data.len() as u32).to_le_bytes());
    data_to_sign.extend_from_slice(&manifest_data);
    data_to_sign.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    data_to_sign.extend_from_slice(&payload);

    // Sign the data
    let signature: Signature = signing_key.sign(&data_to_sign);

    // Build final .novpkg
    let mut pkg_data = Vec::new();
    pkg_data.extend_from_slice(MAGIC);
    pkg_data.extend_from_slice(&signature.to_bytes());
    pkg_data.extend_from_slice(&data_to_sign);

    let pkg_name = format!("{}.novpkg", app_dir.file_name().unwrap().to_string_lossy());
    let pkg_path = os_root.join("packages").join(&pkg_name);
    fs::create_dir_all(pkg_path.parent().unwrap()).ok();

    fs::write(&pkg_path, pkg_data).expect("Failed to write .novpkg");

    println!("✅ Packaged successfully!");
    println!("📦 Created: {}", pkg_path.display());
}
