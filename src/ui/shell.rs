//! NovOS Graphical Shell

use crate::framebuffer::FB;
use crate::framebuffer::color;

const MAX_INPUT: usize = 80;
const MAX_LINES: usize = 8;
const CHAR_W: u32 = 8;
const CHAR_H: u32 = 16;

/// Shell state
pub struct Shell {
    input:      [u8; MAX_INPUT],
    input_len:  usize,
    lines:      [[u8; 120]; MAX_LINES],
    line_colors:[u32; MAX_LINES],
    line_count: usize,
}

impl Shell {
    pub const fn new() -> Self {
        Shell {
            input:       [0; MAX_INPUT],
            input_len:   0,
            lines:       [[0; 120]; MAX_LINES],
            line_colors: [0; MAX_LINES],
            line_count:  0,
        }
    }

    pub fn line_count(&self) -> usize { self.line_count }
    pub fn lines(&self) -> &[[u8; 120]] { &self.lines }
    pub fn line_colors(&self) -> &[u32] { &self.line_colors }
    pub fn get_line(&self, index: usize) -> (&str, u32) {
        if index >= self.line_count {
            return ("", color::LIGHT_GRAY);
        }

        let line = &self.lines[index];
        let len = line.iter().position(|&b| b == 0).unwrap_or(line.len());
        let text = core::str::from_utf8(&line[..len]).unwrap_or("");
        (text, self.line_colors[index])
    }
    pub fn get_input_str(&self) -> &str {
        core::str::from_utf8(&self.input[..self.input_len]).unwrap_or("")
    }

    /// Add a line to the output history
    pub fn push_line(&mut self, text: &str, color: u32) {
        // Log to serial port for headless verification
        crate::serial::print(text);
        crate::serial::print("\n");

        // Scroll up if full
        if self.line_count >= MAX_LINES {
            for i in 0..MAX_LINES - 1 {
                self.lines[i] = self.lines[i + 1];
                self.line_colors[i] = self.line_colors[i + 1];
            }
            self.line_count = MAX_LINES - 1;
        }
        let bytes = text.as_bytes();
        let len = bytes.len().min(119);
        self.lines[self.line_count][..len].copy_from_slice(&bytes[..len]);
        self.lines[self.line_count][len] = 0;
        self.line_colors[self.line_count] = color;
        self.line_count += 1;
    }

    /// Handle a keypress
    pub fn handle_key(&mut self, c: u8) {
        match c {
            b'\n' | b'\r' => {
                if self.input_len > 0 {
                    // Echo input with current path
                    use alloc::format;
                    let path = crate::fs::CURRENT_PATH.lock();
                    let s = format!("NOV [{}] > {}", *path, core::str::from_utf8(&self.input[..self.input_len]).unwrap_or(""));
                    drop(path);
                    self.push_line(&s, color::WHITE);

                    // Copy command to local buffer to avoid borrow conflict
                    let mut cmd_buf = [0u8; MAX_INPUT];
                    cmd_buf[..self.input_len].copy_from_slice(&self.input[..self.input_len]);
                    let cmd = core::str::from_utf8(&cmd_buf[..self.input_len])
                        .unwrap_or("").trim();
                    // Need to copy cmd to owned buffer since we call &mut self
                    let mut owned = [0u8; MAX_INPUT];
                    let cmd_bytes = cmd.as_bytes();
                    owned[..cmd_bytes.len()].copy_from_slice(cmd_bytes);
                    let cmd_len = cmd_bytes.len();
                    self.input_len = 0;
                    let cmd_str = core::str::from_utf8(&owned[..cmd_len]).unwrap_or("");
                    if let Some(lines) = crate::voice::try_voice_command(cmd_str) {
                        for line in &lines {
                            self.push_line(line, color::NOV_CYAN);
                        }
                        crate::voice::speak(&lines);
                    } else {
                        self.process(cmd_str);
                    }
                }
            }
            0x08 => {
                // Backspace
                if self.input_len > 0 {
                    self.input_len -= 1;
                }
            }
            c if c >= 0x20 && c < 0x7F => {
                if self.input_len < MAX_INPUT - 1 {
                    self.input[self.input_len] = c;
                    self.input_len += 1;
                }
            }
            _ => {}
        }
    }

    /// Process a command and push response
    pub fn process(&mut self, cmd: &str) {
        let mut parts = cmd.split_whitespace();
        if let Some(first) = parts.next() {
            match first {
                "help" => {
                    self.push_line("NOV: Apps: files, settings, ps, mem, vmem, exec, kill", color::NOV_CYAN);
                    self.push_line("NOV: Files: ls/dir, cd, mkdir, cat, write, rm, save-garage, load-garage, sync", color::NOV_CYAN);
                    self.push_line("NOV: Network: ifconfig, ping, udp-send, http-get", color::NOV_CYAN);
                    self.push_line("NOV: Process: ps, kill <pid>, exec <path>, vmem, mem, status", color::NOV_CYAN);
                    self.push_line("NOV: Design: ndl [inspect|accent|version|sound|principles]", color::NOV_CYAN);
                    self.push_line("NOV: System: level, theme, voice, obj, cap, about, clear", color::NOV_CYAN);
                    self.push_line("NOV: Garage: garage [list|add|remove|select]", color::NOV_CYAN);
                    self.push_line("NOV: AI: nov [ask|diagnose|service]", color::NOV_CYAN);
                    self.push_line("NOV: Diagnostics: obd [status|connect|read|codes|clear]", color::NOV_CYAN);
                }
                "garage" => {
                    let sub = parts.next();
                    match sub {
                        None | Some("list") => {
                            self.push_line("NOV: Your Garage:", color::NOV_CYAN);
                            let db = crate::nov::GARAGE.lock();
                            if db.vehicles.is_empty() {
                                self.push_line("  No vehicles in garage.", color::LIGHT_GRAY);
                            } else {
                                for (i, car) in db.vehicles.iter().enumerate() {
                                    use alloc::format;
                                    let col = match car.status.as_str() {
                                        s if s.contains("Stage") => color::NOV_YELLOW,
                                        s if s.contains("Turbo") => color::NOV_ORANGE,
                                        s if s.contains("Stock") => color::LIGHT_GRAY,
                                        _ => color::NOV_CYAN,
                                    };
                                    let s = format!("  {}. {} {} {}  [{}]", i + 1, car.year, car.make, car.model, car.status);
                                    self.push_line(&s, col);
                                }
                            }
                        }
                        Some("select") => {
                            if let Some(idx_str) = parts.next() {
                                if let Ok(idx_val) = idx_str.parse::<usize>() {
                                    let db = crate::nov::GARAGE.lock();
                                    if idx_val > 0 && idx_val <= db.vehicles.len() {
                                        let car = &db.vehicles[idx_val - 1];
                                        *crate::nov::SELECTED_VEHICLE.lock() = Some(idx_val);
                                        crate::obd::populate_dtcs_for_vehicle(&car.model);
                                        crate::ui::request_redraw();
                                        use alloc::format;
                                        self.push_line(&format!("NOV: Specs for {} {} {}", car.year, car.make, car.model), color::NOV_CYAN);
                                        self.push_line(&format!("  VIN: {} | Mileage: {} mi", car.vin, car.mileage), color::LIGHT_GRAY);
                                        self.push_line(&format!("  Engine: {} HP | {} lb-ft torque | Build: {}", car.hp, car.torque, car.status), color::NOV_YELLOW);
                                        self.push_line("  Service History:", color::NOV_GREEN);
                                        if car.service_history.is_empty() {
                                            self.push_line("    None.", color::LIGHT_GRAY);
                                        } else {
                                            for rec in &car.service_history {
                                                self.push_line(&format!("    @ {} mi: {}", rec.mileage, rec.description), color::LIGHT_GRAY);
                                            }
                                        }
                                    } else {
                                        self.push_line("NOV: Invalid vehicle index.", color::NOV_ORANGE);
                                    }
                                } else {
                                    self.push_line("NOV: Index must be a number.", color::NOV_ORANGE);
                                }
                            } else {
                                self.push_line("NOV: Usage: garage select <index>", color::NOV_ORANGE);
                            }
                        }
                        Some("add") => {
                            if let Some(year_str) = parts.next() {
                                if let Ok(year_val) = year_str.parse::<u32>() {
                                    if let Some(make_str) = parts.next() {
                                        let mut model_str = alloc::string::String::new();
                                        for p in parts {
                                            if !model_str.is_empty() {
                                                model_str.push(' ');
                                            }
                                            model_str.push_str(p);
                                        }
                                        if !model_str.is_empty() {
                                            let mut db = crate::nov::GARAGE.lock();
                                            use alloc::format;
                                            use crate::nov::Vehicle;
                                            let vin_val = format!("NOVVIN{}STG8{:04}", year_val, db.vehicles.len() + 1);
                                            let new_car = Vehicle {
                                                year: year_val,
                                                make: alloc::string::String::from(make_str),
                                                model: model_str,
                                                vin: vin_val,
                                                hp: 150,
                                                torque: 140,
                                                mileage: 12000,
                                                status: alloc::string::String::from("Stock"),
                                                service_history: alloc::vec::Vec::new(),
                                            };
                                            let name = format!("{} {} {}", new_car.year, new_car.make, new_car.model);
                                            db.vehicles.push(new_car);
                                            self.push_line(&format!("NOV: Added {} to your garage.", name), color::NOV_GREEN);
                                        } else {
                                            self.push_line("NOV: Usage: garage add <year> <make> <model>", color::NOV_ORANGE);
                                        }
                                    } else {
                                        self.push_line("NOV: Usage: garage add <year> <make> <model>", color::NOV_ORANGE);
                                    }
                                } else {
                                    self.push_line("NOV: Year must be a number.", color::NOV_ORANGE);
                                }
                            } else {
                                self.push_line("NOV: Usage: garage add <year> <make> <model>", color::NOV_ORANGE);
                            }
                        }
                        Some("remove") => {
                            if let Some(idx_str) = parts.next() {
                                if let Ok(idx_val) = idx_str.parse::<usize>() {
                                    let mut db = crate::nov::GARAGE.lock();
                                    if idx_val > 0 && idx_val <= db.vehicles.len() {
                                        let removed = db.vehicles.remove(idx_val - 1);
                                        *crate::nov::SELECTED_VEHICLE.lock() = None;
                                        use alloc::format;
                                        self.push_line(&format!("NOV: Removed {} {} {}.", removed.year, removed.make, removed.model), color::NOV_GREEN);
                                    } else {
                                        self.push_line("NOV: Invalid vehicle index.", color::NOV_ORANGE);
                                    }
                                } else {
                                    self.push_line("NOV: Index must be a number.", color::NOV_ORANGE);
                                }
                            } else {
                                self.push_line("NOV: Usage: garage remove <index>", color::NOV_ORANGE);
                            }
                        }
                        Some(unknown) => {
                            use alloc::format;
                            self.push_line(&format!("NOV: Unknown garage command '{}'.", unknown), color::NOV_ORANGE);
                        }
                    }
                }
                "nov" => {
                    let sub = parts.next();
                    match sub {
                        Some("ask") => {
                            let mut q_str = alloc::string::String::new();
                            for p in parts {
                                if !q_str.is_empty() { q_str.push(' '); }
                                q_str.push_str(p);
                            }
                            let trimmed_q = q_str.trim_matches('"');
                            if trimmed_q.is_empty() {
                                self.push_line(&crate::ncl::err("Usage: nov ask \"<question>\""), color::NOV_ORANGE);
                            } else {
                                let ans = crate::nov::ask_question(trimmed_q);
                                for line in ans {
                                    // Each NOV response goes through NCL
                                    self.push_line(&crate::ncl::translate(&line), color::NOV_CYAN);
                                }
                            }
                        }
                        Some("diagnose") => {
                            if let Some(code) = parts.next() {
                                if let Some((desc, rec)) = crate::nov::diagnose_code(code) {
                                    use alloc::format;
                                    self.push_line(&crate::ncl::msg(&format!("{} Code: {}", crate::ncl::term("DTC"), code)), color::NOV_YELLOW);
                                    self.push_line(&crate::ncl::translate(&format!("  Description: {}", desc)), color::WHITE);
                                    self.push_line(&crate::ncl::translate(&format!("  Recommendation: {}", rec)), color::LIGHT_GRAY);
                                } else {
                                    use alloc::format;
                                    self.push_line(&crate::ncl::err(&format!("Code '{}' not in database.", code)), color::NOV_ORANGE);
                                }
                            } else {
                                use alloc::format;
                                self.push_line(&crate::ncl::err(&format!("Usage: nov diagnose <{} code>", crate::ncl::term("DTC"))), color::NOV_ORANGE);
                            }
                        }
                        Some("service") => {
                            if let Some("schedule") = parts.next() {
                                let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
                                if let Some(sel_idx) = selected_opt {
                                    let db = crate::nov::GARAGE.lock();
                                    if sel_idx > 0 && sel_idx <= db.vehicles.len() {
                                        let car = &db.vehicles[sel_idx - 1];
                                        let sched = crate::nov::get_service_schedule(car);
                                        for line in sched {
                                            self.push_line(&line, color::NOV_CYAN);
                                        }
                                    } else {
                                        self.push_line("NOV: Selected index out of bounds.", color::NOV_ORANGE);
                                    }
                                } else {
                                    self.push_line("NOV: No vehicle selected. Select a car first via:", color::NOV_YELLOW);
                                    self.push_line("  garage select <index>", color::LIGHT_GRAY);
                                }
                            } else {
                                self.push_line("NOV: Usage: nov service schedule", color::NOV_ORANGE);
                            }
                        }
                        _ => {
                            self.push_line("NOV: Commands: nov ask, nov diagnose, nov service schedule", color::NOV_ORANGE);
                        }
                    }
                }
                "ifconfig" => {
                    let online = crate::net::DRIVER.lock().is_some();
                    let status_str = if online { "UP / ONLINE" } else { "DOWN / OFFLINE" };
                    let status_col = if online { color::NOV_GREEN } else { color::NOV_RED };
                    use alloc::format;
                    self.push_line(&format!("eth0 Status: {}", status_str), status_col);
                    
                    let mac = *crate::net::NET_MAC.lock();
                    self.push_line(&format!("  MAC Address: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]), color::LIGHT_GRAY);
                    
                    let ip = *crate::net::NET_IP.lock();
                    self.push_line(&format!("  IP Address : {}.{}.{}.{}", 
                        ip[0], ip[1], ip[2], ip[3]), color::LIGHT_GRAY);
                    
                    let tx_cnt = crate::net::NET_STATS_TX.lock().packets;
                    let rx_cnt = crate::net::NET_STATS_RX.lock().packets;
                    self.push_line(&format!("  Packets TX:  {}  |  Packets RX:  {}", tx_cnt, rx_cnt), color::WHITE);
                }
                "ping" => {
                    if let Some(ip_str) = parts.next() {
                        let mut parsed_ip = [0u8; 4];
                        let mut success = true;
                        let mut i = 0;
                        for part in ip_str.split('.') {
                            if i < 4 {
                                if let Ok(val) = part.parse::<u8>() {
                                    parsed_ip[i] = val;
                                    i += 1;
                                } else {
                                    success = false;
                                }
                            } else {
                                success = false;
                            }
                        }
                        if success && i == 4 {
                            use alloc::format;
                            self.push_line(&format!("NOV: Resolving MAC for {}.{}.{}.{}...",
                                parsed_ip[0], parsed_ip[1], parsed_ip[2], parsed_ip[3]), color::NOV_YELLOW);
                            crate::net::stack::send_arp_request(&parsed_ip);
                        } else {
                            self.push_line("NOV: ping: Invalid IP format (use x.x.x.x)", color::NOV_ORANGE);
                        }
                    } else {
                        self.push_line("NOV: Usage: ping <ip_address>", color::NOV_ORANGE);
                    }
                }
                "udp-send" => {
                    let rest = cmd.trim_start().strip_prefix("udp-send").unwrap_or("").trim();
                    let mut tokens = rest.splitn(3, |c: char| c.is_whitespace());
                    if let (Some(ip_str), Some(port_str), Some(content_part)) = (tokens.next(), tokens.next(), tokens.next()) {
                        let mut parsed_ip = [0u8; 4];
                        let mut success = true;
                        let mut i = 0;
                        for part in ip_str.split('.') {
                            if i < 4 {
                                if let Ok(val) = part.parse::<u8>() {
                                    parsed_ip[i] = val;
                                    i += 1;
                                } else {
                                    success = false;
                                }
                            } else {
                                success = false;
                            }
                        }
                        
                        if let Ok(port) = port_str.parse::<u16>() {
                            if success && i == 4 {
                                let content = if content_part.starts_with('"') && content_part.ends_with('"') {
                                    &content_part[1..content_part.len() - 1]
                                } else {
                                    content_part
                                };
                                
                                use alloc::format;
                                self.push_line(&format!("NOV: Transmitting UDP to {}.{}.{}.{}:{}...",
                                    parsed_ip[0], parsed_ip[1], parsed_ip[2], parsed_ip[3], port), color::NOV_YELLOW);
                                
                                crate::net::stack::send_udp_packet(&parsed_ip, &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff], 7777, port, content.as_bytes());
                                self.push_line("NOV: Transmission complete.", color::NOV_GREEN);
                            } else {
                                self.push_line("NOV: udp-send: Invalid IP format", color::NOV_ORANGE);
                            }
                        } else {
                            self.push_line("NOV: udp-send: Invalid port", color::NOV_ORANGE);
                        }
                    } else {
                        self.push_line("NOV: Usage: udp-send <ip> <port> \"<message>\"", color::NOV_ORANGE);
                    }
                }
                "ls" | "dir" => {
                    let path = crate::fs::CURRENT_PATH.lock().clone();
                    match crate::fs::list_dir(&path) {
                        Ok(entries) => {
                            if entries.is_empty() {
                                self.push_line("  (empty directory)", color::LIGHT_GRAY);
                            } else {
                                for (name, is_dir) in entries {
                                    use alloc::format;
                                    if is_dir {
                                        self.push_line(&format!("  {}/", name), color::NOV_CYAN);
                                    } else {
                                        self.push_line(&format!("  {}", name), color::WHITE);
                                    }
                                }
                            }
                        }
                        Err(e) => {
                            use alloc::format;
                            self.push_line(&format!("NOV: Error listing directory: {}", e), color::NOV_ORANGE);
                        }
                    }
                }
                "cd" => {
                    if let Some(target) = parts.next() {
                        let current = crate::fs::CURRENT_PATH.lock().clone();
                        let target_normalized = crate::fs::normalize_path(&current, target);
                        if let Some(node) = crate::fs::resolve_path(&target_normalized) {
                            if node.lock().is_dir {
                                *crate::fs::CURRENT_PATH.lock() = target_normalized;
                            } else {
                                self.push_line("NOV: cd: not a directory", color::NOV_ORANGE);
                            }
                        } else {
                            self.push_line("NOV: cd: directory not found", color::NOV_ORANGE);
                        }
                    } else {
                        *crate::fs::CURRENT_PATH.lock() = alloc::string::String::from("/");
                    }
                }
                "mkdir" => {
                    if let Some(name) = parts.next() {
                        let current = crate::fs::CURRENT_PATH.lock().clone();
                        let full_path = crate::fs::normalize_path(&current, name);
                        match crate::fs::create_dir(&full_path) {
                            Ok(_) => {
                                use alloc::format;
                                self.push_line(&format!("NOV: Directory '{}' created.", name), color::NOV_GREEN);
                            }
                            Err(e) => {
                                use alloc::format;
                                self.push_line(&format!("NOV: mkdir error: {}", e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: mkdir <name>", color::NOV_ORANGE);
                    }
                }
                "cat" => {
                    if let Some(name) = parts.next() {
                        let current = crate::fs::CURRENT_PATH.lock().clone();
                        let full_path = crate::fs::normalize_path(&current, name);
                        match crate::fs::read_file(&full_path) {
                            Ok(bytes) => {
                                if let Ok(s) = core::str::from_utf8(&bytes) {
                                    for line in s.lines() {
                                        self.push_line(line, color::WHITE);
                                    }
                                } else {
                                    self.push_line("NOV: cat: binary data cannot be read", color::NOV_ORANGE);
                                }
                            }
                            Err(e) => {
                                use alloc::format;
                                self.push_line(&format!("NOV: cat error: {}", e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: cat <file>", color::NOV_ORANGE);
                    }
                }
                "write" => {
                    let rest = cmd.trim_start().strip_prefix("write").unwrap_or("").trim();
                    if rest.is_empty() {
                        self.push_line("NOV: Usage: write <file> \"<content>\"", color::NOV_ORANGE);
                    } else {
                        let mut tokens = rest.splitn(2, |c: char| c.is_whitespace());
                        if let Some(filename) = tokens.next() {
                            let content_part = tokens.next().unwrap_or("").trim();
                            let content = if content_part.starts_with('"') && content_part.ends_with('"') {
                                &content_part[1..content_part.len() - 1]
                            } else {
                                content_part
                            };

                            let current = crate::fs::CURRENT_PATH.lock().clone();
                            let full_path = crate::fs::normalize_path(&current, filename);
                            
                            match crate::fs::write_file(&full_path, content.as_bytes().to_vec()) {
                                Ok(_) => {
                                    use alloc::format;
                                    self.push_line(&format!("NOV: Wrote to '{}'.", filename), color::NOV_GREEN);
                                    
                                    if full_path == "/config/theme.txt" {
                                        if crate::ui::set_theme_by_name(content) {
                                            self.push_line(&format!("NOV: Theme dynamically updated to {}.", content), crate::ui::get_theme_color());
                                            crate::ui::draw_boot_screen();
                                        }
                                    }
                                }
                                Err(e) => {
                                    use alloc::format;
                                    self.push_line(&format!("NOV: write error: {}", e), color::NOV_ORANGE);
                                }
                            }
                        } else {
                            self.push_line("NOV: Usage: write <file> \"<content>\"", color::NOV_ORANGE);
                        }
                    }
                }
                "rm" => {
                    if let Some(name) = parts.next() {
                        let current = crate::fs::CURRENT_PATH.lock().clone();
                        let full_path = crate::fs::normalize_path(&current, name);
                        match crate::fs::remove_node(&full_path) {
                            Ok(_) => {
                                use alloc::format;
                                self.push_line(&format!("NOV: Removed '{}'.", name), color::NOV_GREEN);
                            }
                            Err(e) => {
                                use alloc::format;
                                self.push_line(&format!("NOV: rm error: {}", e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: rm <name>", color::NOV_ORANGE);
                    }
                }
                "save-garage" => {
                    let count = crate::nov::save_all_to_vfs();
                    use alloc::format;
                    self.push_line(&format!("NOV: Saved {} vehicle profiles to /garage/", count), color::NOV_GREEN);
                }
                "load-garage" => {
                    if crate::nov::load_all_from_vfs() {
                        let count = crate::nov::GARAGE.lock().vehicles.len();
                        use alloc::format;
                        self.push_line(&format!("NOV: Loaded {} vehicles from /garage/.", count), color::NOV_GREEN);
                        *crate::nov::SELECTED_VEHICLE.lock() = None;
                        crate::ui::request_redraw();
                    } else {
                        self.push_line("NOV: No valid profiles found in /garage/.", color::NOV_ORANGE);
                    }
                }
                "sync" => {
                    let _ = crate::nov::save_all_to_vfs();
                    match crate::fs::persist::save_to_disk() {
                        Ok(bytes) => {
                            use alloc::format;
                            self.push_line(&format!("NOV: Synced VFS to disk ({} bytes).", bytes), color::NOV_GREEN);
                        }
                        Err(e) => {
                            use alloc::format;
                            self.push_line(&format!("NOV: Sync failed: {}", e), color::NOV_ORANGE);
                        }
                    }
                }
                "status" => {
                    use alloc::format;
                    let disk = if crate::fs::persist::disk_available() { "yes" } else { "no" };
                    let obd = match *crate::obd::OBD_STATE.lock() {
                        crate::obd::ObdState::Connected => "connected",
                        crate::obd::ObdState::Disconnected => "disconnected",
                    };
                    let mode = if *crate::obd::VIRTUAL_MODE.lock() { "virtual" } else { "hardware" };
                    let used_kb = crate::ik::memory::heap_used() / 1024;
                    let free_kb = crate::ik::memory::heap_free() / 1024;
                    self.push_line(&crate::ncl::msg(&format!("NovOS v0.3 | disk={} {} elm327={}", disk, crate::ncl::term("OBD"), mode)), color::NOV_GREEN);
                    self.push_line(&crate::ncl::msg(&format!("Heap used={}KB free={}KB", used_kb, free_kb)), color::LIGHT_GRAY);
                    self.push_line(&crate::ncl::msg(&format!("Experience Level: {}", crate::ncl::current_level().name())), color::LIGHT_GRAY);
                    self.push_line(&crate::ncl::msg(&format!("{}", crate::ik::scheduler::stats())), color::LIGHT_GRAY);
                    self.push_line(&crate::ncl::msg(&format!("ticks={} objects={}", crate::ik::timer::ticks(), crate::objects::STORE.lock().objects.len())), color::LIGHT_GRAY);
                }
                "level" => {
                    use alloc::format;
                    match parts.next() {
                        Some("1") | Some("beginner") => {
                            crate::ncl::apply_first_boot_selection(1);
                            self.push_line("NOV: Mode set — Beginner. Simple language enabled.", color::NOV_GREEN);
                        }
                        Some("2") | Some("enthusiast") => {
                            crate::ncl::apply_first_boot_selection(2);
                            self.push_line("NOV: Mode set — Enthusiast.", color::NOV_GREEN);
                        }
                        Some("3") | Some("professional") => {
                            crate::ncl::apply_first_boot_selection(3);
                            self.push_line("NOV: Mode set — Professional. Workshop terminology active.", color::NOV_GREEN);
                        }
                        _ => {
                            let cur = crate::ncl::current_level().name();
                            self.push_line(&format!("NOV: Current level: {}", cur), color::NOV_CYAN);
                            self.push_line("NOV: Usage: level <1|beginner|2|enthusiast|3|professional>", color::LIGHT_GRAY);
                            self.push_line("NOV: 1 = Beginner  2 = Enthusiast  3 = Professional", color::LIGHT_GRAY);
                        }
                    }
                }
                "ps" => {
                    self.push_line("NOV: Process Table:", color::NOV_CYAN);
                    for line in crate::ik::process::list() {
                        self.push_line(&line, color::LIGHT_GRAY);
                    }
                }
                "mem" => {
                    use alloc::format;
                    let used_kb = crate::ik::memory::heap_used() / 1024;
                    let free_kb = crate::ik::memory::heap_free() / 1024;
                    let total_kb = (crate::ik::memory::HEAP_SIZE) / 1024;
                    self.push_line(&format!("NOV: Memory — total={}KB used={}KB free={}KB",
                        total_kb, used_kb, free_kb), color::NOV_CYAN);
                    let pct = (used_kb * 100) / total_kb.max(1);
                    self.push_line(&format!("NOV: Heap utilization: {}%", pct), color::LIGHT_GRAY);
                }
                "exec" => {
                    if let Some(path) = parts.next() {
                        let name = parts.next().unwrap_or(path);
                        use alloc::format;
                        match crate::ik::elf::spawn_from_vfs(path, name) {
                            Ok(pid) => {
                                self.push_line(&format!("NOV: Spawned '{}' as PID {}", name, pid), color::NOV_GREEN);
                            }
                            Err(e) => {
                                self.push_line(&format!("NOV: exec failed: {}", e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: exec <path> [name]", color::NOV_ORANGE);
                        self.push_line("NOV: Example: exec /bin/hello hello", color::LIGHT_GRAY);
                    }
                }
                "run" => {
                    if let Some(app_id) = parts.next() {
                        use alloc::format;
                        match crate::runtime::lifecycle::launch_app(app_id) {
                            Ok(pid) => {
                                self.push_line(&format!("NOV: Launched '{}' as PID {}", app_id, pid), color::NOV_GREEN);
                            }
                            Err(e) => {
                                self.push_line(&format!("NOV: Failed to run {}: {}", app_id, e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: run <app_id>", color::NOV_ORANGE);
                        self.push_line("NOV: Example: run nov.terminal", color::LIGHT_GRAY);
                    }
                }
                "kill" => {
                    if let Some(pid_str) = parts.next() {
                        use alloc::format;
                        if let Ok(pid) = pid_str.parse::<u64>() {
                            crate::ik::process::kill(pid);
                            self.push_line(&format!("NOV: Killed PID {}", pid), color::NOV_ORANGE);
                        } else {
                            self.push_line("NOV: kill: invalid PID", color::NOV_ORANGE);
                        }
                    } else {
                        self.push_line("NOV: Usage: kill <pid>", color::NOV_ORANGE);
                    }
                }
                "vmem" => {
                    use alloc::format;
                    let phys_kb = crate::ik::vmem::phys_allocated() / 1024;
                    self.push_line(&format!("NOV: Physical memory allocated: {}KB", phys_kb), color::NOV_CYAN);
                    self.push_line("NOV: Kernel: identity-mapped upper half (0xFFFF8000...)", color::LIGHT_GRAY);
                    self.push_line("NOV: User:   code@0x400000, stack@0x7FFF...", color::LIGHT_GRAY);
                }
                "ndl" => {
                    use alloc::format;
                    match parts.next() {
                        Some("inspect") => {
                            crate::ndl::inspector::toggle();
                            let on = crate::ndl::inspector::is_visible();
                            self.push_line(if on { "NDL: Inspector OPEN — Ctrl+Shift+I to close" }
                                           else  { "NDL: Inspector CLOSED" }, color::NOV_CYAN);
                            crate::ui::request_redraw();
                        }
                        Some("accent") => {
                            if let Some(name) = parts.next() {
                                if let Some(a) = crate::ndl::AccentColor::from_name(name) {
                                    crate::ndl::set_accent(a);
                                    self.push_line(&format!("NDL: Accent → {}", a.name()), crate::ndl::accent());
                                    crate::ui::request_redraw();
                                } else {
                                    self.push_line("NDL: Accents: blue, red, yellow, orange, green, white", color::NOV_CYAN);
                                }
                            } else {
                                self.push_line(&format!("NDL: Current accent: {}", crate::ndl::ACCENT.lock().name()), crate::ndl::accent());
                            }
                        }
                        Some("version") => {
                            self.push_line(&format!("NDL: {}", crate::ndl::principles::version()), color::NOV_CYAN);
                            self.push_line("NDL: Engines: Color, Motion, Sound, Typography, Components, Inspector", color::LIGHT_GRAY);
                            self.push_line("NDL: ALE (Automotive Language Engine): see 'level' command", color::LIGHT_GRAY);
                        }
                        Some("sound") => {
                            match parts.next() {
                                Some("on")  => { crate::ndl::sound::set_enabled(true);  self.push_line("NDL: Sound ON", color::NOV_GREEN); }
                                Some("off") => { crate::ndl::sound::set_enabled(false); self.push_line("NDL: Sound OFF", color::NOV_ORANGE); }
                                Some("test") => {
                                    self.push_line("NDL: Playing sound test...", color::NOV_CYAN);
                                    crate::ndl::sound::success();
                                }
                                _ => {
                                    let on = crate::ndl::sound::enabled();
                                    self.push_line(&format!("NDL: Sound {}", if on {"ON"} else {"OFF"}), color::NOV_CYAN);
                                    self.push_line("NDL: Usage: ndl sound <on|off|test>", color::LIGHT_GRAY);
                                }
                            }
                        }
                        Some("principles") => {
                            self.push_line("NDL: NovOS Design Language Principles:", color::NOV_CYAN);
                            self.push_line("  1. Clarity before decoration", color::LIGHT_GRAY);
                            self.push_line("  2. Motion should communicate, never distract", color::LIGHT_GRAY);
                            self.push_line("  3. Whitespace is luxury", color::LIGHT_GRAY);
                            self.push_line("  4. Every pixel has a purpose", color::LIGHT_GRAY);
                            self.push_line("  5. Automotive inspiration, not imitation", color::LIGHT_GRAY);
                        }
                        _ => {
                            self.push_line("NDL: NovOS Design Language 1.0", color::NOV_CYAN);
                            self.push_line("NDL: Commands: inspect, accent, version, sound, principles", color::LIGHT_GRAY);
                        }
                    }
                }                "theme" => {
                    if let Some(col_str) = parts.next() {
                        if crate::ui::set_theme_by_name(col_str) {
                            use alloc::format;
                            self.push_line(&format!("NOV: Accent updated — {}.", crate::ndl::ACCENT.lock().name()), crate::ndl::accent());
                            let _ = crate::fs::write_file("/config/theme.txt", format!("{}\n", col_str).into_bytes());
                            crate::ui::request_redraw();
                        } else {
                            self.push_line("NOV: Available accents:", color::NOV_CYAN);
                            self.push_line("  blue, red, yellow, orange, green, white", color::LIGHT_GRAY);
                            self.push_line("  Or: Electric Blue, Performance Red, AMG Yellow", color::LIGHT_GRAY);
                            self.push_line("  Or: McLaren Orange, British Racing Green, Platinum White", color::LIGHT_GRAY);
                        }
                    } else {
                        use alloc::format;
                        self.push_line(&format!("NOV: Current accent: {}", crate::ndl::ACCENT.lock().name()), crate::ndl::accent());
                        self.push_line("NOV: Usage: theme <accent-name>", color::LIGHT_GRAY);
                    }
                }
                "http-get" => {
                    if let Some(url) = parts.next() {
                        self.push_line(&alloc::format!("NOV: Fetching {}...", url), color::LIGHT_GRAY);
                        crate::ui::request_redraw();
                        
                        match crate::net::http::get(url) {
                            Ok(res) => {
                                for line in res.lines().take(20) {
                                    self.push_line(line, color::WHITE);
                                }
                            }
                            Err(e) => {
                                self.push_line(&alloc::format!("NOV: HTTP Error: {}", e), color::NOV_ORANGE);
                            }
                        }
                    } else {
                        self.push_line("NOV: Usage: http-get <url>", color::NOV_ORANGE);
                    }
                }
                "voice" => {
                    match parts.next() {
                        Some("on") => {
                            *crate::voice::VOICE_ENABLED.lock() = true;
                            self.push_line("NOV: Voice keyword engine enabled.", color::NOV_GREEN);
                        }
                        Some("off") => {
                            *crate::voice::VOICE_ENABLED.lock() = false;
                            self.push_line("NOV: Voice keyword engine disabled.", color::NOV_ORANGE);
                        }
                        _ => {
                            let on = *crate::voice::VOICE_ENABLED.lock();
                            self.push_line(if on { "NOV: Voice engine ON. Try: hey nov why is my engine overheating?" } else { "NOV: Voice engine OFF." }, color::NOV_CYAN);
                        }
                    }
                }
                "obj" => {
                    use alloc::format;
                    match parts.next() {
                        Some("list") => {
                            self.push_line("NOV: Living objects:", color::NOV_CYAN);
                            for line in crate::objects::list_summary() {
                                self.push_line(&line, color::LIGHT_GRAY);
                            }
                        }
                        Some("create") => {
                            if let Some(name) = parts.next() {
                                let id = crate::objects::STORE.lock().create(name, crate::objects::ObjectType::Generic, b"");
                                self.push_line(&format!("NOV: Created object #{} '{}'.", id, name), color::NOV_GREEN);
                            } else {
                                self.push_line("NOV: Usage: obj create <name>", color::NOV_ORANGE);
                            }
                        }
                        Some("write") => {
                            if let (Some(id_str), Some(text)) = (parts.next(), parts.next()) {
                                if let Ok(id) = id_str.parse::<u32>() {
                                    let write_cap = {
                                        let store = crate::objects::STORE.lock();
                                        store.get(id).map(|o| o.write_cap)
                                    };
                                    if let Some(cap) = write_cap {
                                        match crate::objects::STORE.lock().write(id, cap, text.as_bytes()) {
                                            Ok(v) => self.push_line(&format!("NOV: Object #{} updated to v{}.", id, v), color::NOV_GREEN),
                                            Err(e) => self.push_line(&format!("NOV: {}", e), color::NOV_ORANGE),
                                        }
                                    } else {
                                        self.push_line("NOV: Object not found.", color::NOV_ORANGE);
                                    }
                                }
                            } else {
                                self.push_line("NOV: Usage: obj write <id> <text>", color::NOV_ORANGE);
                            }
                        }
                        _ => self.push_line("NOV: Usage: obj [list|create|write]", color::NOV_ORANGE),
                    }
                }
                "cap" => {
                    self.push_line("NOV: Capability tokens:", color::NOV_CYAN);
                    for line in crate::ik::capability::list() {
                        self.push_line(&line, color::LIGHT_GRAY);
                    }
                }
                "music" => {
                    let sub = parts.next();
                    match sub {
                        Some("play") => {
                            crate::speaker::music::play();
                            self.push_line("NOV: Synthwave background music playing...", color::NOV_GREEN);
                        }
                        Some("stop") => {
                            crate::speaker::music::stop();
                            self.push_line("NOV: Music stopped.", color::NOV_GREEN);
                        }
                        _ => {
                            self.push_line("NOV: Usage: music <play|stop>", color::NOV_ORANGE);
                        }
                    }
                }
                "obd" => {
                    let sub = parts.next();
                    match sub {
                        Some("status") => {
                            use alloc::format;
                            let ctrl = unsafe { crate::usb::USB_CONTROLLER };
                            if let Some(c) = ctrl {
                                self.push_line(&format!("USB Host Controller: Bus {:02X}, Slot {:02X}, Func {:02X}", c.bus, c.slot, c.func), color::NOV_GREEN);
                                self.push_line(&format!("  Hardware ID: 0x{:04X}:0x{:04X}", c.vendor_id, c.device_id), color::LIGHT_GRAY);
                                self.push_line(&format!("  Port 1: {}", crate::usb::enum_usb_devices()), color::NOV_CYAN);
                            } else {
                                self.push_line("USB: Host Controller not found on PCI.", color::NOV_RED);
                            }
                            let state = *crate::obd::OBD_STATE.lock();
                            let state_str = match state {
                                crate::obd::ObdState::Connected => "Connected",
                                crate::obd::ObdState::Disconnected => "Disconnected",
                            };
                            let col = match state {
                                crate::obd::ObdState::Connected => color::NOV_GREEN,
                                crate::obd::ObdState::Disconnected => color::NOV_ORANGE,
                            };
                            self.push_line(&format!("OBD-II Link Status: {}", state_str), col);
                        }
                        Some("connect") => {
                            let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
                            if selected_opt.is_none() {
                                self.push_line("OBD: Connection failed. No vehicle selected in garage!", color::NOV_ORANGE);
                            } else {
                                self.push_line("OBD: Connecting via ELM327...", color::NOV_YELLOW);
                                match crate::obd::connect() {
                                    Ok(()) => {
                                        let idx = selected_opt.unwrap() - 1;
                                        let model = crate::nov::GARAGE.lock().vehicles.get(idx)
                                            .map(|v| v.model.clone()).unwrap_or_default();
                                        crate::obd::populate_dtcs_for_vehicle(&model);
                                        let mode = if *crate::obd::VIRTUAL_MODE.lock() { "Virtual" } else { "Hardware" };
                                        use alloc::format;
                                        self.push_line(&format!("OBD: {} ELM327 link established (ISO 15765-4).", mode), color::NOV_GREEN);
                                        crate::ui::request_redraw();
                                    }
                                    Err(e) => {
                                        use alloc::format;
                                        self.push_line(&format!("OBD: Connect failed: {}", e), color::NOV_RED);
                                    }
                                }
                            }
                        }
                        Some("read") => {
                            let state = *crate::obd::OBD_STATE.lock();
                            if state != crate::obd::ObdState::Connected {
                                use alloc::format;
                                self.push_line(&crate::ncl::err(&format!("Not connected to {}. Type 'obd connect' first.", crate::ncl::term("ECU"))), color::NOV_RED);
                            } else if let Some(pid) = parts.next() {
                                use alloc::format;
                                match crate::obd::read_pid(pid) {
                                    Ok((val, unit, desc)) => {
                                        let mut pid_upper = alloc::string::String::new();
                                        for c in pid.chars() { pid_upper.push(c.to_ascii_uppercase()); }
                                        self.push_line(&crate::ncl::ok(&format!("{} ({}) = {} {}", pid_upper, desc, val, unit)), color::NOV_GREEN);
                                    }
                                    Err(e) => self.push_line(&crate::ncl::err(e), color::NOV_ORANGE),
                                }
                            } else {
                                use alloc::format;
                                self.push_line(&crate::ncl::err(&format!("Usage: obd read <{}>", crate::ncl::term("PID"))), color::NOV_ORANGE);
                            }
                        }
                        Some("codes") => {
                            let state = *crate::obd::OBD_STATE.lock();
                            if state != crate::obd::ObdState::Connected {
                                self.push_line(&crate::ncl::err("Not connected to ECU. Type 'obd connect' first."), color::NOV_RED);
                            } else {
                                let dtcs = crate::obd::ACTIVE_DTCS.lock();
                                if dtcs.is_empty() {
                                    use alloc::format;
                                    self.push_line(&crate::ncl::ok(&format!("No {} stored. System OK.", crate::ncl::term("DTC"))), color::NOV_GREEN);
                                } else {
                                    use alloc::format;
                                    self.push_line(&crate::ncl::warn(&format!("Active {}s:", crate::ncl::term("DTC"))), color::NOV_YELLOW);
                                    for code in dtcs.iter() {
                                        if let Some((desc, rec)) = crate::nov::diagnose_code(code) {
                                            self.push_line(&format!("  {}: {}", code, crate::ncl::translate(desc)), color::WHITE);
                                            self.push_line(&format!("    Fix: {}", crate::ncl::translate(rec)), color::LIGHT_GRAY);
                                        } else {
                                            self.push_line(&format!("  {}: Unknown code", code), color::WHITE);
                                        }
                                    }
                                }
                            }
                        }
                        Some("clear") => {
                            let state = *crate::obd::OBD_STATE.lock();
                            if state != crate::obd::ObdState::Connected {
                                self.push_line("OBD: Error - Not connected to ECU. Type 'obd connect' first.", color::NOV_RED);
                            } else {
                                self.push_line("OBD: Clearing diagnostic trouble codes...", color::NOV_YELLOW);
                                crate::obd::clear_dtcs();
                                self.push_line("OBD: DTCs cleared successfully. Check Engine Light deactivated.", color::NOV_GREEN);
                                crate::ui::request_redraw();
                            }
                        }
                        _ => {
                            self.push_line("OBD: Usage: obd [status|connect|read|codes|clear]", color::NOV_ORANGE);
                        }
                    }
                }
                "files" | "explorer" => {
                    crate::platform::lifecycle::launch("nov.files");
                    crate::ui::request_redraw();
                    self.push_line(&crate::ncl::msg("Opening file explorer..."), color::NOV_CYAN);
                }
                "settings" | "prefs" => {
                    crate::platform::lifecycle::launch("nov.settings");
                    crate::ui::request_redraw();
                    self.push_line(&crate::ncl::msg("Opening settings..."), color::NOV_CYAN);
                }
                "terminal" | "term" => {
                    crate::platform::lifecycle::launch("nov.terminal");
                    crate::ui::request_redraw();
                    self.push_line(&crate::ncl::msg("Opening terminal..."), color::NOV_CYAN);
                }
                "monitor" | "sysmon" => {
                    crate::platform::lifecycle::launch("nov.monitor");
                    crate::ui::request_redraw();
                    self.push_line(&crate::ncl::msg("Opening system monitor..."), color::NOV_CYAN);
                }
                "search" | "nova" => {
                    crate::ui::nova::open();
                    crate::ui::request_redraw();
                    self.push_line(&crate::ncl::msg("Search opened."), color::NOV_CYAN);
                }
                "sandbox" => {
                    let _ = crate::apps::sandbox::open();
                    self.push_line("NOV: NovUI Sandbox opened.", color::NOV_CYAN);
                }
                "devoverlay" | "dev" => {
                    crate::novui::devoverlay::toggle();
                    let on = crate::novui::devoverlay::is_enabled();
                    self.push_line(if on { "NOV: Dev Overlay ON (Ctrl+Alt+D)" }
                                   else  { "NOV: Dev Overlay OFF" }, color::NOV_CYAN);
                    crate::ui::request_redraw();
                }
                "about" => {
                    self.push_line("NOV: NovOS - The Car Enthusiast's OS", color::NOV_YELLOW);
                    self.push_line("NOV: Built from scratch in Rust.", color::LIGHT_GRAY);
                }
                "clear" => {
                    self.line_count = 0;
                }
                "stress" => {
                    self.push_line("NOV: Beginning UI stress test. Press Ctrl+C to stop (if supported).", color::NOV_YELLOW);
                    crate::serial::print("STRESS: Loop starting\n");
                    // Spin forever, constantly drawing and yielding
                    loop {
                        crate::ui::draw_boot_screen();
                        crate::ik::scheduler::yield_now();
                    }
                }
                "" => {}
                _ => {
                    use alloc::format;
                    self.push_line(&format!("NOV: Unknown command '{}'.", first), color::NOV_ORANGE);
                }
            }
        }
    }

    /// Draw the shell panel
    pub fn draw(&self, x: u32, y: u32, w: u32, h: u32) {
        let fb = FB.lock();
        let theme_col = crate::ui::get_theme_color();

        // Panel background
        fb.fill_rect(x, y, w, h, 0x00_08_05_12);
        fb.draw_rect(x, y, w, h, theme_col);

        // Title bar
        fb.fill_rect(x, y, w, 22, 0x00_00_44_55);
        fb.draw_str(x + 8, y + 4, "NOV ASSISTANT", theme_col, 0x00_00_44_55);
        fb.draw_str(x + w - 80, y + 4, "INTERACTIVE", color::NOV_GREEN, 0x00_00_44_55);

        // Output lines
        let lines_y = y + 26;
        for i in 0..self.line_count {
            let line_y = lines_y + (i as u32 * (CHAR_H + 2));
            if line_y + CHAR_H > y + h - 24 { break; }
            let text = core::str::from_utf8(&self.lines[i]).unwrap_or("");
            let text = text.trim_end_matches('\0');
            fb.draw_str(x + 8, line_y, text, self.line_colors[i], 0x00_08_05_12);
        }

        // Input line at bottom
        let input_y = y + h - 22;
        fb.fill_rect(x, input_y, w, 22, 0x00_05_03_0A);
        fb.hline(x, input_y, w, theme_col);

        // Prompt
        use alloc::format;
        let current_path = crate::fs::CURRENT_PATH.lock();
        let prompt = format!("NOV [{}] > ", *current_path);
        fb.draw_str(x + 8, input_y + 4, &prompt, theme_col, 0x00_05_03_0A);

        // Input text
        let input_x = x + 8 + (prompt.len() as u32 * CHAR_W);
        if self.input_len > 0 {
            let text = core::str::from_utf8(&self.input[..self.input_len])
                .unwrap_or("");
            fb.draw_str(input_x, input_y + 4, text, color::WHITE, 0x00_05_03_0A);
        }

        // Cursor block
        let cursor_x = input_x + (self.input_len as u32 * CHAR_W);
        fb.fill_rect(cursor_x, input_y + 4, CHAR_W, CHAR_H, theme_col);
    }
}
