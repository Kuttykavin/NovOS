use std::path::Path;
use crate::manifest::BuildManifest;

pub fn run(os_root: &Path) {
    let manifest_path = os_root.join("build/manifest.json");
    let manifest = BuildManifest::load(&manifest_path).unwrap_or_default();

    println!("NovOS\n");
    println!("Ignition Kernel v{}", manifest.kernel_version);
    println!("NDL 1.0");
    println!("NovDesktop 1.0");
    println!("NovUI 1.0\n");

    println!("Workspace: Development");
    println!("Build Timestamp: {}", manifest.timestamp);
}
