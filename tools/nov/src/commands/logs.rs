use std::path::Path;
use std::fs;

pub fn run(os_root: &Path) {
    println!("=== NovOS Logs ===");
    let logs_dir = os_root.join("logs");

    if !logs_dir.exists() {
        println!("No logs directory found.");
        return;
    }

    let latest = logs_dir.join("latest.log");
    if latest.exists() {
        if let Ok(contents) = fs::read_to_string(&latest) {
            println!("{}", contents);
        } else {
            println!("Could not read latest.log");
        }
    } else {
        println!("No latest.log found.");
    }
}
