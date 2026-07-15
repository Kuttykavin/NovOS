use alloc::vec::Vec;
use crate::net::{NET_IP, NET_MAC, NET_GATEWAY, NET_DNS, stack::send_udp_packet};

const DHCP_CLIENT_PORT: u16 = 68;
const DHCP_SERVER_PORT: u16 = 67;

pub fn discover() {
    crate::serial::print("DHCP: Sending Discover...\n");
    let mut payload = alloc::vec![0u8; 240];
    
    payload[0] = 1; // Boot Request
    payload[1] = 1; // Ethernet
    payload[2] = 6; // MAC len
    
    // XID (Transaction ID)
    payload[4..8].copy_from_slice(&0x11223344u32.to_be_bytes());
    
    // Broadcast flag
    payload[10..12].copy_from_slice(&0x8000u16.to_be_bytes());
    
    let mac = *NET_MAC.lock();
    payload[28..34].copy_from_slice(&mac);
    
    // Magic Cookie
    payload[236..240].copy_from_slice(&[0x63, 0x82, 0x53, 0x63]);
    
    // Options
    payload.push(53); // Message Type
    payload.push(1);  // Len 1
    payload.push(1);  // DHCP Discover
    
    payload.push(55); // Parameter Request List
    payload.push(3);  // Len 3
    payload.push(1);  // Subnet Mask
    payload.push(3);  // Router (Gateway)
    payload.push(6);  // Domain Name Server
    
    payload.push(255); // End

    let broadcast_ip = [255, 255, 255, 255];
    let broadcast_mac = [0xFF; 6];
    
    send_udp_packet(&broadcast_ip, &broadcast_mac, DHCP_CLIENT_PORT, DHCP_SERVER_PORT, &payload);
}

pub fn handle_packet(data: &[u8]) {
    if data.len() < 240 { return; }
    
    let op = data[0];
    if op != 2 { return; } // Boot Reply
    
    let xid = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    if xid != 0x11223344 { return; }
    
    let offered_ip = [data[16], data[17], data[18], data[19]];
    let mut msg_type = 0;
    let mut gateway = [0u8; 4];
    let mut dns = [0u8; 4];
    
    let mut i = 240;
    while i < data.len() {
        let opt = data[i];
        if opt == 255 { break; }
        if opt == 0 {
            i += 1;
            continue;
        }
        let len = data[i + 1] as usize;
        let val = &data[i + 2 .. i + 2 + len];
        
        match opt {
            53 => { // Message Type
                msg_type = val[0];
            }
            3 => { // Router
                if len >= 4 { gateway.copy_from_slice(&val[0..4]); }
            }
            6 => { // DNS
                if len >= 4 { dns.copy_from_slice(&val[0..4]); }
            }
            _ => {}
        }
        i += 2 + len;
    }
    
    if msg_type == 2 { // Offer
        crate::serial::print("DHCP: Received Offer. Sending Request...\n");
        request(&offered_ip);
    } else if msg_type == 5 { // Ack
        *NET_IP.lock() = offered_ip;
        if gateway != [0, 0, 0, 0] { *NET_GATEWAY.lock() = gateway; }
        if dns != [0, 0, 0, 0] { *NET_DNS.lock() = dns; }
        
        use alloc::format;
        crate::serial::print(&format!("DHCP: ACK! IP={}.{}.{}.{}, Gateway={}.{}.{}.{}, DNS={}.{}.{}.{}\n", 
            offered_ip[0], offered_ip[1], offered_ip[2], offered_ip[3],
            gateway[0], gateway[1], gateway[2], gateway[3],
            dns[0], dns[1], dns[2], dns[3]
        ));
    }
}

pub fn request(ip: &[u8; 4]) {
    let mut payload = alloc::vec![0u8; 240];
    
    payload[0] = 1; // Boot Request
    payload[1] = 1; // Ethernet
    payload[2] = 6; // MAC len
    payload[4..8].copy_from_slice(&0x11223344u32.to_be_bytes()); // XID
    payload[10..12].copy_from_slice(&0x8000u16.to_be_bytes()); // Broadcast flag
    
    let mac = *NET_MAC.lock();
    payload[28..34].copy_from_slice(&mac);
    payload[236..240].copy_from_slice(&[0x63, 0x82, 0x53, 0x63]); // Magic Cookie
    
    payload.push(53); // Message Type
    payload.push(1);
    payload.push(3);  // DHCP Request
    
    payload.push(50); // Requested IP
    payload.push(4);
    payload.extend_from_slice(ip);
    
    payload.push(255); // End

    let broadcast_ip = [255, 255, 255, 255];
    let broadcast_mac = [0xFF; 6];
    
    send_udp_packet(&broadcast_ip, &broadcast_mac, DHCP_CLIENT_PORT, DHCP_SERVER_PORT, &payload);
}
