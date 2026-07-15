use std::path::Path;
use std::fs;

pub fn run(os_root: &Path) {
    println!("=== NovOS Clean ===");

    let target_dir = os_root.join("target");
    let build_dir = os_root.join("build");
    let logs_dir = os_root.join("logs");
    let iso_file = os_root.join("novos.iso");

    let mut cleaned = false;

    if target_dir.exists() {
        if fs::remove_dir_all(&target_dir).is_ok() {
            println!("Removed target directory");
            cleaned = true;
        }
    }
    if build_dir.exists() {
        if fs::remove_dir_all(&build_dir).is_ok() {
            println!("Removed build directory");
            cleaned = true;
        }
    }
    if logs_dir.exists() {
        if fs::remove_dir_all(&logs_dir).is_ok() {
            println!("Removed logs directory");
            cleaned = true;
        }
    }
    if iso_file.exists() {
        if fs::remove_file(&iso_file).is_ok() {
            println!("Removed novos.iso");
            cleaned = true;
        }
    }

    if cleaned {
        println!("Cleanup complete.");
    } else {
        println!("Nothing to clean.");
    }
}
