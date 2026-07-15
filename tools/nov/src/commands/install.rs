use std::path::Path;
use std::fs::{self, OpenOptions};
use std::process::exit;
use std::io::Write;

pub fn run(os_root: &Path, pkg_path_str: &str) {
    println!("Installing '{}' to live NovOS VM...", pkg_path_str);
    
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

    let pkg_data = fs::read(&pkg_path).expect("Failed to read package file");

    println!("Connecting to VirtualBox COM1 pipe at \\\\.\\pipe\\novos_com1...");
    let pipe_path = r"\\.\pipe\novos_com1";
    
    let mut pipe = match OpenOptions::new().write(true).open(pipe_path) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error connecting to VM serial pipe: {}", e);
            eprintln!("Make sure the NovOS VM is running and configured with a named pipe at {}", pipe_path);
            exit(1);
        }
    };

    println!("Sending {} bytes...", pkg_data.len());
    if let Err(e) = pipe.write_all(&pkg_data) {
        eprintln!("Error sending data to VM: {}", e);
        exit(1);
    }
    pipe.flush().unwrap();

    println!("✅ Package transmitted successfully!");
    println!("The NovOS daemon should now register the package and update the UI.");
}
