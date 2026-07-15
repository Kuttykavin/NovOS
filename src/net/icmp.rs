use alloc::vec::Vec;
use crate::net::{NET_IP, NET_MAC, stack::{checksum, send_udp_packet}}; // using send_udp_packet's logic is for UDP, we need a send_ip_packet!

pub fn handle_packet(packet: &[u8], src_ip: &[u8; 4], src_mac: &[u8; 6]) {
    if packet.len() < 8 { return; }
    
    let icmp_type = packet[0];
    let icmp_code = packet[1];
    // packet[2..4] is checksum
    
    if icmp_type == 8 && icmp_code == 0 { // Echo Request
        let mut reply = alloc::vec![0u8; packet.len()];
        reply.copy_from_slice(packet);
        
        reply[0] = 0; // Echo Reply
        reply[1] = 0; // Code 0
        reply[2] = 0; // Clear checksum
        reply[3] = 0;
        
        let cksum = checksum(&reply);
        reply[2..4].copy_from_slice(&cksum.to_be_bytes());
        
        crate::serial::print("NET: Received ICMP Ping. Sending Reply...\n");
        send_icmp_packet(src_ip, src_mac, &reply);
    } else if icmp_type == 0 && icmp_code == 0 {
        crate::serial::print("NET: Received ICMP Ping Reply!\n");
    }
}

pub fn send_icmp_packet(dest_ip: &[u8; 4], dest_mac: &[u8; 6], payload: &[u8]) {
    let packet_len = 14 + 20 + payload.len();
    let mut packet = alloc::vec![0u8; packet_len];

    // Ethernet Header
    packet[0..6].copy_from_slice(dest_mac);
    let our_mac = *NET_MAC.lock();
    packet[6..12].copy_from_slice(&our_mac);
    packet[12..14].copy_from_slice(&0x0800u16.to_be_bytes()); // IPv4

    // IPv4 Header
    packet[14] = 0x45; // V4, IHL 5
    packet[15] = 0x00;
    let ip_len = (20 + payload.len()) as u16;
    packet[16..18].copy_from_slice(&ip_len.to_be_bytes());
    packet[18..20].copy_from_slice(&0x5678u16.to_be_bytes()); // ID
    packet[20..22].copy_from_slice(&0x0000u16.to_be_bytes()); // Flags/Frag
    packet[22] = 64; // TTL
    packet[23] = 1; // Protocol: ICMP
    let my_ip = *NET_IP.lock();
    packet[26..30].copy_from_slice(&my_ip);
    packet[30..34].copy_from_slice(dest_ip);

    let ip_cksum = checksum(&packet[14..34]);
    packet[24..26].copy_from_slice(&ip_cksum.to_be_bytes());

    // Payload
    packet[34..34 + payload.len()].copy_from_slice(payload);

    if let Some(drv) = crate::net::DRIVER.lock().as_mut() {
        drv.send_packet(&packet);
        crate::net::NET_STATS_TX.lock().packets += 1;
    }
}

pub fn ping(target_ip: [u8; 4]) {
    // We assume the MAC is broadcast for simplicity if ARP isn't cached
    let dest_mac = [0xFF; 6]; 
    
    let mut icmp = alloc::vec![0u8; 8 + 32]; // Header + 32 bytes data
    icmp[0] = 8; // Echo request
    icmp[1] = 0; // Code
    // Checksum at 2,3
    icmp[4..6].copy_from_slice(&0x1234u16.to_be_bytes()); // Identifier
    icmp[6..8].copy_from_slice(&0x0001u16.to_be_bytes()); // Seq
    
    // Fill data
    for i in 0..32 {
        icmp[8 + i] = (i & 0xFF) as u8;
    }
    
    let cksum = checksum(&icmp);
    icmp[2..4].copy_from_slice(&cksum.to_be_bytes());
    
    send_icmp_packet(&target_ip, &dest_mac, &icmp);
    crate::serial::print("NET: Ping request sent.\n");
}
