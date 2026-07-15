use std::path::Path;
use std::fs;

pub fn run_all(os_root: &Path) {
    println!("Validating all applications...\n");
    let apps_dir = os_root.join("src").join("apps");
    if !apps_dir.exists() {
        eprintln!("❌ Apps directory not found at {:?}", apps_dir);
        std::process::exit(1);
    }

    let mut total = 0;
    let mut passed = 0;
    
    // Recursive search for manifest.toml files
    let mut dirs_to_visit = vec![apps_dir];
    
    while let Some(current_dir) = dirs_to_visit.pop() {
        if let Ok(entries) = fs::read_dir(current_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs_to_visit.push(path);
                } else if path.is_file() && path.file_name() == Some(std::ffi::OsStr::new("manifest.toml")) {
                    total += 1;
                    if validate_manifest(&path) {
                        passed += 1;
                    }
                }
            }
        }
    }

    println!("\n==================================");
    if passed == total {
        println!("✅ Validation Summary: {}/{} apps passed", passed, total);
    } else {
        println!("❌ Validation Summary: {}/{} apps passed", passed, total);
        std::process::exit(1);
    }
}

fn validate_manifest(target: &Path) -> bool {
    let content = match fs::read_to_string(target) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Failed to read manifest {:?}: {}", target, e);
            return false;
        }
    };

    let mut has_errors = false;
    let mut parsed_id = false;
    let mut parsed_name = false;
    let mut parsed_version = false;
    let mut parsed_entry = false;
    let mut app_id = String::new();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        
        if line.starts_with("id =") {
            let id = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            app_id = id.to_string();
            if !id.starts_with("nov.") {
                has_errors = true;
            } else {
                parsed_id = true;
            }
        } else if line.starts_with("name =") {
            parsed_name = true;
        } else if line.starts_with("version =") {
            let ver = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            let parts: Vec<&str> = ver.split('.').collect();
            if parts.len() != 3 {
                has_errors = true;
            } else {
                parsed_version = true;
            }
        } else if line.starts_with("entry_point =") {
            let ep = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            if !ep.starts_with("bin/") {
                has_errors = true;
            } else {
                parsed_entry = true;
            }
        } else if line.starts_with("permissions =") {
            let perms_str = line.split('=').nth(1).unwrap().trim();
            if perms_str.starts_with('[') && perms_str.ends_with(']') {
                let inner = &perms_str[1..perms_str.len()-1];
                let perms: Vec<&str> = inner.split(',').map(|s| s.trim().trim_matches('"')).filter(|s| !s.is_empty()).collect();
                for p in &perms {
                    if !p.contains('.') {
                        has_errors = true;
                    }
                }
            } else {
                has_errors = true;
            }
        }
    }

    if !parsed_id || !parsed_name || !parsed_version || !parsed_entry {
        has_errors = true;
    }

    if has_errors {
        println!("❌ {}", target.parent().unwrap().file_name().unwrap().to_string_lossy());
        false
    } else {
        println!("✅ {}", app_id);
        true
    }
}

pub fn run(os_root: &Path, app_id: &str) {
    println!("Validating manifest for '{}'...", app_id);

    // Try finding manifest.toml
    let target = os_root.join("src").join("apps").join(app_id).join("manifest.toml");
    let target = if target.exists() {
        target
    } else {
        Path::new(app_id).to_path_buf()
    };

    if !target.exists() {
        eprintln!("❌ Could not find manifest at {:?}", target);
        std::process::exit(1);
    }

    let content = match fs::read_to_string(&target) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("❌ Failed to read manifest: {}", e);
            std::process::exit(1);
        }
    };

    let mut has_errors = false;
    let mut parsed_id = false;
    let mut parsed_name = false;
    let mut parsed_version = false;
    let mut parsed_entry = false;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        
        if line.starts_with("id =") {
            let id = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            if !id.starts_with("nov.") {
                eprintln!("❌ Warning: App ID '{}' does not start with 'nov.'", id);
                has_errors = true;
            } else {
                println!("✅ ID: {}", id);
                parsed_id = true;
            }
        } else if line.starts_with("name =") {
            let name = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            println!("✅ Name: {}", name);
            parsed_name = true;
        } else if line.starts_with("version =") {
            let ver = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            let parts: Vec<&str> = ver.split('.').collect();
            if parts.len() != 3 {
                eprintln!("❌ Invalid version format. Must be x.y.z");
                has_errors = true;
            } else {
                println!("✅ Version: {}", ver);
                parsed_version = true;
            }
        } else if line.starts_with("entry_point =") {
            let ep = line.split('=').nth(1).unwrap().trim().trim_matches('"');
            if !ep.starts_with("bin/") {
                eprintln!("❌ Entry point should start with 'bin/'");
                has_errors = true;
            } else {
                println!("✅ Entry Point: {}", ep);
                parsed_entry = true;
            }
        } else if line.starts_with("permissions =") {
            let perms_str = line.split('=').nth(1).unwrap().trim();
            if perms_str.starts_with('[') && perms_str.ends_with(']') {
                let inner = &perms_str[1..perms_str.len()-1];
                let mut valid_perms = true;
                let perms: Vec<&str> = inner.split(',').map(|s| s.trim().trim_matches('"')).filter(|s| !s.is_empty()).collect();
                for p in &perms {
                    if !p.contains('.') {
                        eprintln!("❌ Invalid permission '{}'. Must be domain.action", p);
                        valid_perms = false;
                        has_errors = true;
                    }
                }
                if valid_perms {
                    println!("✅ Permissions: {} requested", perms.len());
                }
            } else {
                eprintln!("❌ 'permissions' must be an array of strings like [\"domain.action\"]");
                has_errors = true;
            }
        }
    }

    if !parsed_id { eprintln!("❌ Missing 'id'"); has_errors = true; }
    if !parsed_name { eprintln!("❌ Missing 'name'"); has_errors = true; }
    if !parsed_version { eprintln!("❌ Missing 'version'"); has_errors = true; }
    if !parsed_entry { eprintln!("❌ Missing 'entry_point'"); has_errors = true; }

    if has_errors {
        eprintln!("\n❌ Validation failed.");
        std::process::exit(1);
    } else {
        println!("\n✅ Manifest is valid.");
    }
}
