//! Minimal TCP/IP Stack (Ethernet, ARP, IPv4, UDP)
//!
//! Implements basic protocol parsing, responding to ARP requests, and handling UDP port 7777 loops.

use alloc::vec::Vec;
use alloc::string::String;
use core::sync::atomic::{AtomicU32, Ordering};

/// Compute 16-bit Internet Checksum
pub fn checksum(data: &[u8]) -> u16 {
    let mut sum: u32 = 0;
    for i in (0..data.len()).step_by(2) {
        if i + 1 < data.len() {
            sum += u16::from_be_bytes([data[i], data[i + 1]]) as u32;
        } else {
            sum += (data[i] as u32) << 8;
        }
    }
    while (sum >> 16) != 0 {
        sum = (sum & 0xffff) + (sum >> 16);
    }
    !(sum as u16)
}

/// Parse and route an incoming Ethernet frame
pub fn handle_packet(packet: &[u8]) {
    if packet.len() < 14 { return; }

    let dest_mac = &packet[0..6];
    let src_mac = &packet[6..12];
    let ether_type = u16::from_be_bytes([packet[12], packet[13]]);

    match ether_type {
        0x0806 => { // ARP
            if packet.len() < 42 { return; }
            let arp = &packet[14..42];
            let opcode = u16::from_be_bytes([arp[6], arp[7]]);
            let sender_mac = &arp[8..14];
            let sender_ip = &arp[14..18];
            let target_ip = &arp[24..28];

            if opcode == 2 { // ARP Reply
                use alloc::format;
                let formatted = format!("ARP Reply: {}.{}.{}.{} is {:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                    sender_ip[0], sender_ip[1], sender_ip[2], sender_ip[3],
                    sender_mac[0], sender_mac[1], sender_mac[2], sender_mac[3], sender_mac[4], sender_mac[5]
                );
                {
                    let mut shell = crate::ui::SHELL.lock();
                    shell.push_line(&formatted, 0x00_00_FF_00); // Green
                }
                crate::ui::draw_boot_screen();
            } else if opcode == 1 { // ARP Request
                if target_ip == [10, 0, 2, 15] {
                    send_arp_reply(sender_mac, sender_ip);
                }
            }
        }
        0x0800 => { // IPv4
            if packet.len() < 34 { return; }
            let ip = &packet[14..34];
            let protocol = ip[9];
            let dest_ip = &ip[16..20];
            let src_ip = &ip[12..16];

            let my_ip = *crate::net::NET_IP.lock();
            if dest_ip == my_ip || dest_ip == [255, 255, 255, 255] {
                if protocol == 1 { // ICMP
                    let payload = &packet[34..];
                    let mut src_ip_array = [0; 4];
                    src_ip_array.copy_from_slice(src_ip);
                    let mut src_mac_array = [0; 6];
                    src_mac_array.copy_from_slice(src_mac);
                    crate::net::icmp::handle_packet(payload, &src_ip_array, &src_mac_array);
                } else if protocol == 6 { // TCP
                    let payload = &packet[34..];
                    let mut src_ip_array = [0; 4];
                    src_ip_array.copy_from_slice(src_ip);
                    let mut src_mac_array = [0; 6];
                    src_mac_array.copy_from_slice(src_mac);
                    crate::net::tcp::handle_packet(payload, &src_ip_array, &src_mac_array);
                } else if protocol == 17 { // UDP
                    if packet.len() < 42 { return; }
                    let udp = &packet[34..42];
                    let src_port = u16::from_be_bytes([udp[0], udp[1]]);
                    let dest_port = u16::from_be_bytes([udp[2], udp[3]]);
                    let len = u16::from_be_bytes([udp[4], udp[5]]) as usize;

                    if len < 8 || packet.len() < 34 + len { return; }
                    let payload = &packet[42..34 + len];

                    if dest_port == 68 {
                        crate::net::dhcp::handle_packet(payload);
                    } else if dest_port == 50053 {
                        crate::net::dns::handle_packet(payload);
                    } else if dest_port == 7777 {
                        if let Ok(msg) = core::str::from_utf8(payload) {
                            use alloc::format;
                            let formatted = format!("UDP [from {}.{}.{}.{}]: {}", src_ip[0], src_ip[1], src_ip[2], src_ip[3], msg);
                            {
                                let mut shell = crate::ui::SHELL.lock();
                                shell.push_line(&formatted, 0x00_FF_88_00); // Orange
                            }
                            crate::ui::draw_boot_screen();

                            // Auto-reply
                            send_udp_packet(src_ip, src_mac, 7777, src_port, b"ACK: Received payload.");
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

/// Send an ARP Reply
pub fn send_arp_reply(target_mac: &[u8], target_ip: &[u8]) {
    let mut reply = [0u8; 42];

    // Ethernet Header
    reply[0..6].copy_from_slice(target_mac);
    let our_mac = {
        let drv = crate::net::DRIVER.lock();
        drv.as_ref().map(|d| d.mac).unwrap_or([0; 6])
    };
    reply[6..12].copy_from_slice(&our_mac);
    reply[12..14].copy_from_slice(&0x0806u16.to_be_bytes()); // ARP

    // ARP Packet
    reply[14..16].copy_from_slice(&0x0001u16.to_be_bytes()); // Ethernet
    reply[16..18].copy_from_slice(&0x0800u16.to_be_bytes()); // IPv4
    reply[18] = 6;
    reply[19] = 4;
    reply[20..22].copy_from_slice(&0x0002u16.to_be_bytes()); // Reply
    reply[22..28].copy_from_slice(&our_mac);
    reply[28..32].copy_from_slice(&*crate::net::NET_IP.lock());
    reply[32..38].copy_from_slice(target_mac);
    reply[38..42].copy_from_slice(target_ip);

    if let Some(drv) = crate::net::DRIVER.lock().as_mut() {
        drv.send_packet(&reply);
        crate::net::NET_STATS_TX.lock().packets += 1;
    }
}

/// Send an ARP Request
pub fn send_arp_request(target_ip: &[u8]) {
    let mut req = [0u8; 42];

    // Ethernet Header
    req[0..6].copy_from_slice(&[0xff, 0xff, 0xff, 0xff, 0xff, 0xff]); // Broadcast
    let our_mac = {
        let drv = crate::net::DRIVER.lock();
        drv.as_ref().map(|d| d.mac).unwrap_or([0; 6])
    };
    req[6..12].copy_from_slice(&our_mac);
    req[12..14].copy_from_slice(&0x0806u16.to_be_bytes()); // ARP

    // ARP Packet
    req[14..16].copy_from_slice(&0x0001u16.to_be_bytes()); // Ethernet
    req[16..18].copy_from_slice(&0x0800u16.to_be_bytes()); // IPv4
    req[18] = 6;
    req[19] = 4;
    req[20..22].copy_from_slice(&0x0001u16.to_be_bytes()); // Request
    req[22..28].copy_from_slice(&our_mac);
    req[28..32].copy_from_slice(&*crate::net::NET_IP.lock());
    req[32..38].copy_from_slice(&[0, 0, 0, 0, 0, 0]);
    req[38..42].copy_from_slice(target_ip);

    if let Some(drv) = crate::net::DRIVER.lock().as_mut() {
        drv.send_packet(&req);
        crate::net::NET_STATS_TX.lock().packets += 1;
    }
}

/// Send a UDP/IP Packet
pub fn send_udp_packet(dest_ip: &[u8], dest_mac: &[u8], src_port: u16, dest_port: u16, data: &[u8]) {
    let packet_len = 14 + 20 + 8 + data.len();
    let mut packet = alloc::vec![0u8; packet_len];

    // Ethernet Header
    packet[0..6].copy_from_slice(dest_mac);
    let our_mac = {
        let drv = crate::net::DRIVER.lock();
        drv.as_ref().map(|d| d.mac).unwrap_or([0; 6])
    };
    packet[6..12].copy_from_slice(&our_mac);
    packet[12..14].copy_from_slice(&0x0800u16.to_be_bytes()); // IPv4

    // IPv4 Header
    packet[14] = 0x45; // V4, IHL 5
    packet[15] = 0x00;
    let ip_len = (20 + 8 + data.len()) as u16;
    packet[16..18].copy_from_slice(&ip_len.to_be_bytes());
    packet[18..20].copy_from_slice(&0x5678u16.to_be_bytes()); // ID
    packet[20..22].copy_from_slice(&0x4000u16.to_be_bytes()); // DF flags
    packet[22] = 64; // TTL
    packet[23] = 17; // UDP
    packet[26..30].copy_from_slice(&*crate::net::NET_IP.lock());
    packet[30..34].copy_from_slice(dest_ip);

    let ip_cksum = checksum(&packet[14..34]);
    packet[24..26].copy_from_slice(&ip_cksum.to_be_bytes());

    // UDP Header
    packet[34..36].copy_from_slice(&src_port.to_be_bytes());
    packet[36..38].copy_from_slice(&dest_port.to_be_bytes());
    let udp_len = (8 + data.len()) as u16;
    packet[38..40].copy_from_slice(&udp_len.to_be_bytes());
    packet[40..42].copy_from_slice(&0x0000u16.to_be_bytes()); // Checksum (0 = ignore)

    // Data payload
    packet[42..packet_len].copy_from_slice(data);

    if let Some(drv) = crate::net::DRIVER.lock().as_mut() {
        drv.send_packet(&packet);
        crate::net::NET_STATS_TX.lock().packets += 1;
    }
}

pub fn send_tcp_packet(
    dest_ip: &[u8], dest_mac: &[u8],
    src_port: u16, dest_port: u16,
    seq: u32, ack: u32, flags: u8, payload: &[u8],
) {
    let packet_len = 14 + 20 + 20 + payload.len();
    let mut packet = alloc::vec![0u8; packet_len];

    packet[0..6].copy_from_slice(dest_mac);
    let our_mac = {
        let drv = crate::net::DRIVER.lock();
        drv.as_ref().map(|d| d.mac).unwrap_or([0; 6])
    };
    packet[6..12].copy_from_slice(&our_mac);
    packet[12..14].copy_from_slice(&0x0800u16.to_be_bytes());

    packet[14] = 0x45;
    let ip_len = (20 + 20 + payload.len()) as u16;
    packet[16..18].copy_from_slice(&ip_len.to_be_bytes());
    packet[22] = 64;
    packet[23] = 6;
    packet[26..30].copy_from_slice(&*crate::net::NET_IP.lock());
    packet[30..34].copy_from_slice(dest_ip);
    let ip_cksum = checksum(&packet[14..34]);
    packet[24..26].copy_from_slice(&ip_cksum.to_be_bytes());

    packet[34..36].copy_from_slice(&src_port.to_be_bytes());
    packet[36..38].copy_from_slice(&dest_port.to_be_bytes());
    packet[38..42].copy_from_slice(&seq.to_be_bytes());
    packet[42..46].copy_from_slice(&ack.to_be_bytes());
    packet[46] = 0x50;
    packet[47] = flags;
    packet[48..50].copy_from_slice(&((20 + payload.len()) as u16).to_be_bytes());

    packet[54..54 + payload.len()].copy_from_slice(payload);

    if let Some(drv) = crate::net::DRIVER.lock().as_mut() {
        drv.send_packet(&packet);
        crate::net::NET_STATS_TX.lock().packets += 1;
    }
}

// Client HTTP GET removed
