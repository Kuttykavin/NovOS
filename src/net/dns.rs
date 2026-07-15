use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::net::{NET_IP, NET_MAC, NET_DNS, stack::send_udp_packet};
use crate::ik::scheduler::yield_now;

static DNS_PENDING_TXID: Mutex<Option<u16>> = Mutex::new(None);
static DNS_RESULT: Mutex<Option<[u8; 4]>> = Mutex::new(None);

pub fn resolve(domain: &str) -> Option<[u8; 4]> {
    let mut parts = domain.split('.');
    let mut is_ip = true;
    let mut parsed_ip = [0u8; 4];
    for (i, part) in parts.clone().enumerate() {
        if i >= 4 { is_ip = false; break; }
        if let Ok(num) = part.parse::<u8>() {
            parsed_ip[i] = num;
        } else {
            is_ip = false;
            break;
        }
    }
    if is_ip && parts.count() == 4 {
        return Some(parsed_ip);
    }

    let txid = 0xA1B2;
    *DNS_PENDING_TXID.lock() = Some(txid);
    *DNS_RESULT.lock() = None;

    let mut payload = Vec::new();
    // Header
    payload.extend_from_slice(&txid.to_be_bytes()); // TXID
    payload.extend_from_slice(&0x0100u16.to_be_bytes()); // Standard query
    payload.extend_from_slice(&0x0001u16.to_be_bytes()); // 1 Question
    payload.extend_from_slice(&0x0000u16.to_be_bytes()); // 0 Answers
    payload.extend_from_slice(&0x0000u16.to_be_bytes()); // 0 Authority
    payload.extend_from_slice(&0x0000u16.to_be_bytes()); // 0 Additional

    // Query
    for part in domain.split('.') {
        payload.push(part.len() as u8);
        payload.extend_from_slice(part.as_bytes());
    }
    payload.push(0); // End of name
    payload.extend_from_slice(&0x0001u16.to_be_bytes()); // QTYPE = A
    payload.extend_from_slice(&0x0001u16.to_be_bytes()); // QCLASS = IN

    let dns_ip = *NET_DNS.lock();
    // We assume broadcast MAC for gateway if ARP is not fully cached. 
    // In a real stack, we'd ARP the gateway first.
    let dest_mac = [0xFF; 6]; 

    crate::serial::print("DNS: Sending query...\n");
    send_udp_packet(&dns_ip, &dest_mac, 50053, 53, &payload);

    // Wait up to 5 seconds
    let start_ticks = crate::ik::timer::ticks();
    loop {
        crate::net::poll(); // Ensure we are processing packets
        if let Some(ip) = *DNS_RESULT.lock() {
            *DNS_PENDING_TXID.lock() = None;
            return Some(ip);
        }
        if crate::ik::timer::ticks() - start_ticks > 500 { // 500 ticks = 5 seconds if 100Hz
            break;
        }
        yield_now();
    }
    
    *DNS_PENDING_TXID.lock() = None;
    crate::serial::print("DNS: Timeout.\n");
    None
}

pub fn handle_packet(data: &[u8]) {
    if data.len() < 12 { return; }
    
    let txid = u16::from_be_bytes([data[0], data[1]]);
    if let Some(expected) = *DNS_PENDING_TXID.lock() {
        if txid != expected { return; }
    } else {
        return;
    }
    
    let flags = u16::from_be_bytes([data[2], data[3]]);
    if (flags & 0x8000) == 0 { return; } // Not a response
    
    let qdcount = u16::from_be_bytes([data[4], data[5]]);
    let ancount = u16::from_be_bytes([data[6], data[7]]);
    if ancount == 0 { return; }
    
    let mut i = 12;
    // Skip questions
    for _ in 0..qdcount {
        while i < data.len() && data[i] != 0 {
            if (data[i] & 0xC0) == 0xC0 {
                i += 2;
                break;
            }
            i += 1 + data[i] as usize;
        }
        if i < data.len() && data[i] == 0 {
            i += 1;
        }
        i += 4; // QTYPE + QCLASS
    }
    
    // Parse answers
    for _ in 0..ancount {
        if i >= data.len() { break; }
        
        // Skip name
        if (data[i] & 0xC0) == 0xC0 {
            i += 2;
        } else {
            while i < data.len() && data[i] != 0 {
                i += 1 + data[i] as usize;
            }
            i += 1;
        }
        
        if i + 10 > data.len() { break; }
        
        let atype = u16::from_be_bytes([data[i], data[i+1]]);
        let rdlength = u16::from_be_bytes([data[i+8], data[i+9]]) as usize;
        i += 10;
        
        if atype == 1 && rdlength == 4 && i + 4 <= data.len() { // A record
            let ip = [data[i], data[i+1], data[i+2], data[i+3]];
            *DNS_RESULT.lock() = Some(ip);
            
            use alloc::format;
            crate::serial::print(&format!("DNS: Resolved to {}.{}.{}.{}\n", ip[0], ip[1], ip[2], ip[3]));
            return;
        }
        
        i += rdlength;
    }
}
