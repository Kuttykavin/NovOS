use alloc::vec::Vec;
use crate::ik::drivers::serial;
use crate::ik::scheduler::yield_now;

pub fn start() {
    crate::ik::process::spawn_kernel("NovPackDaemon", daemon_loop);
    crate::serial::print("NovPack Daemon started on COM1.\n");
}

fn daemon_loop() -> ! {
    let mut buffer = Vec::new();
    
    loop {
        if let Some(b) = serial::read_byte() {
            buffer.push(b);
            
            // Check if we have at least the NOPK header (4 bytes)
            if buffer.len() >= 4 && &buffer[0..4] != b"NOPK" {
                // Not a valid package stream, reset
                buffer.clear();
                continue;
            }

            // A valid package has [NOPK 4] + [Sig 64] + [ManifestLen 4] + Manifest + [PayloadLen 4] + Payload
            if buffer.len() >= 72 {
                let manifest_len = u32::from_le_bytes([buffer[68], buffer[69], buffer[70], buffer[71]]) as usize;
                
                let min_size = 72 + manifest_len + 4;
                if buffer.len() >= min_size {
                    let payload_len_idx = 72 + manifest_len;
                    let payload_len = u32::from_le_bytes([
                        buffer[payload_len_idx],
                        buffer[payload_len_idx + 1],
                        buffer[payload_len_idx + 2],
                        buffer[payload_len_idx + 3],
                    ]) as usize;
                    
                    let total_size = min_size + payload_len;
                    
                    if buffer.len() == total_size {
                        // Complete package received!
                        crate::serial::print("NOV: Received complete .novpkg over serial!\n");
                        match super::install_package(&buffer) {
                            Ok(id) => {
                                crate::serial::print("NOV: Package installed successfully: ");
                                crate::serial::print(&id);
                                crate::serial::print("\n");
                            }
                            Err(e) => {
                                crate::serial::print("NOV: Package install failed: ");
                                crate::serial::print(e);
                                crate::serial::print("\n");
                            }
                        }
                        // Reset for next package
                        buffer.clear();
                    } else if buffer.len() > total_size {
                        // Something went wrong, flush and reset
                        buffer.clear();
                    }
                }
            }
        } else {
            // Nothing to read, yield to other processes
            yield_now();
        }
    }
}
