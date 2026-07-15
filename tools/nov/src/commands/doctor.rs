use std::path::Path;
use std::process::Command;

pub fn run(os_root: &Path) {
    println!("=== NovOS Doctor ===");
    let mut all_good = true;

    all_good &= check_dep("Rustc", "rustc", &["--version"]);
    all_good &= check_dep("Python", "python", &["--version"]);
    
    // Check pycdlib
    print!("Checking pycdlib... ");
    let out = Command::new("python").args(&["-c", "import pycdlib"]).output();
    if out.is_ok() && out.unwrap().status.success() {
        println!("OK");
    } else {
        println!("MISSING (pip install pycdlib)");
        all_good = false;
    }

    print!("Checking ISO template... ");
    if os_root.join("novos.iso.bak").exists() {
        println!("OK");
    } else {
        println!("MISSING (novos.iso.bak not found in root)");
        all_good = false;
    }

    // Checking VirtualBox
    all_good &= check_dep("VBoxManage", "VBoxManage", &["--version"]);
    if all_good {
        print!("Checking VM NovOS_Dev... ");
        let out = Command::new("VBoxManage").args(&["showvminfo", "NovOS_Dev"]).output();
        if out.is_ok() && out.unwrap().status.success() {
            println!("OK");
        } else {
            println!("MISSING (Create VM 'NovOS_Dev' in VirtualBox)");
            all_good = false;
        }
    }

    println!("====================");
    if all_good {
        println!("System is ready to build NovOS.");
    } else {
        println!("Please fix the missing dependencies above.");
        std::process::exit(1);
    }
}

fn check_dep(name: &str, cmd: &str, args: &[&str]) -> bool {
    print!("Checking {}... ", name);
    match Command::new(cmd).args(args).output() {
        Ok(out) if out.status.success() => {
            println!("OK");
            true
        }
        _ => {
            println!("MISSING");
            false
        }
    }
}
