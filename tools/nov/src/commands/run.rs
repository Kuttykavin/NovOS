use std::path::Path;
use std::process::{Command, exit};
use std::collections::HashMap;

pub fn run(_os_root: &Path) {
    println!("=== NovOS VM Launch ===");

    // Step 1: Validate VM exists and get its info
    let output = Command::new("VBoxManage")
        .args(&["showvminfo", "NovOS_Dev", "--machinereadable"])
        .output();

    let out = match output {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).to_string(),
        _ => {
            eprintln!("Error: VirtualBox VM 'NovOS_Dev' not found or VBoxManage failed.");
            exit(1);
        }
    };

    // Step 2: Parse machine-readable output
    let mut info = HashMap::new();
    for line in out.lines() {
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim_matches('"');
            let val = v.trim_matches('"');
            info.insert(key, val);
        }
    }

    // Step 3: Validate conditions
    if info.get("VMState") != Some(&"poweroff") {
        eprintln!("Error: VM is not powered off! Current state: {}", info.get("VMState").unwrap_or(&"unknown"));
        exit(1);
    }

    if info.get("memory") != Some(&"128") {
        eprintln!("Error: VM RAM is not configured correctly. Expected: 128 MB.");
        exit(1);
    }

    if info.get("boot1") != Some(&"dvd") {
        eprintln!("Error: Boot order is incorrect. Expected boot1 to be 'dvd'.");
        exit(1);
    }

    if info.get("graphicscontroller") != Some(&"vboxvga") {
        eprintln!("Error: Graphics controller is incorrect. Expected 'vboxvga'.");
        exit(1);
    }

    let iso_path = info.get("IDE Controller-1-0");
    if iso_path.is_none() || !iso_path.unwrap().ends_with("novos.iso") {
        eprintln!("Error: Correct ISO is not attached to the VM.");
        exit(1);
    }

    println!("VM validation successful! Configuring NovPack Serial Injection pipe...");

    // Step 4: Configure Serial Port 1 to host pipe for NovPack live injection
    let _ = Command::new("VBoxManage")
        .args(&[
            "modifyvm", "NovOS_Dev",
            "--uart1", "0x3F8", "4",
            "--uartmode1", "server", r"\\.\pipe\novos_com1"
        ])
        .status();

    println!("Launching NovOS_Dev...");

    // Step 5: Launch VM
    let status = Command::new("VBoxManage")
        .args(&["startvm", "NovOS_Dev"])
        .status()
        .expect("Failed to execute VBoxManage startvm");

    if !status.success() {
        eprintln!("Error: Failed to launch VM.");
        exit(1);
    }
}
