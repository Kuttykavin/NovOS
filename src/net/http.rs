use alloc::string::String;
use alloc::vec::Vec;
use crate::net::{tcp, dns};

pub fn get(url: &str) -> Result<String, &'static str> {
    // Basic parser for "http://domain.com/path"
    if !url.starts_with("http://") {
        return Err("Only http:// is supported");
    }
    
    let without_protocol = &url[7..];
    let slash_idx = without_protocol.find('/').unwrap_or(without_protocol.len());
    let domain = &without_protocol[..slash_idx];
    let path = if slash_idx < without_protocol.len() { &without_protocol[slash_idx..] } else { "/" };
    
    // DNS Resolution
    let ip = dns::resolve(domain).ok_or("DNS resolution failed")?;
    
    crate::serial::print("HTTP: Connecting to ");
    crate::serial::print(domain);
    crate::serial::print("...\n");
    
    let sock_idx = tcp::connect(ip, 80)?;
    
    use alloc::format;
    let req = format!("GET {} HTTP/1.0\r\nHost: {}\r\nConnection: close\r\n\r\n", path, domain);
    tcp::send(sock_idx, req.as_bytes())?;
    
    let mut response_data = Vec::new();
    loop {
        if let Ok(chunk) = tcp::recv(sock_idx, true) {
            if chunk.is_empty() {
                break; // EOF
            }
            response_data.extend_from_slice(&chunk);
        } else {
            break;
        }
    }
    
    tcp::close(sock_idx);
    
    let response_str = String::from_utf8_lossy(&response_data).into_owned();
    Ok(response_str)
}
