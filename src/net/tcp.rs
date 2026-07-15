use alloc::vec::Vec;
use spin::Mutex;
use crate::ik::scheduler::yield_now;
use crate::net::stack::send_tcp_packet;

#[derive(Clone, Copy, PartialEq)]
pub enum TcpState {
    Closed,
    SynSent,
    Established,
    FinWait,
}

pub struct TcpSocket {
    pub state: TcpState,
    pub local_port: u16,
    pub remote_port: u16,
    pub remote_ip: [u8; 4],
    pub remote_mac: [u8; 6],
    pub seq: u32,
    pub ack: u32,
    pub rx_buffer: Vec<u8>,
}

static SOCKETS: Mutex<Option<Vec<TcpSocket>>> = Mutex::new(None);

pub fn init() {
    let mut vec = Vec::new();
    for i in 0..4 {
        vec.push(TcpSocket {
            state: TcpState::Closed,
            local_port: 49152 + i,
            remote_port: 0,
            remote_ip: [0; 4],
            remote_mac: [0xFF; 6],
            seq: 0,
            ack: 0,
            rx_buffer: Vec::new(),
        });
    }
    *SOCKETS.lock() = Some(vec);
}

pub fn handle_packet(packet: &[u8], src_ip: &[u8; 4], src_mac: &[u8; 6]) {
    if packet.len() < 20 { return; }
    
    let src_port = u16::from_be_bytes([packet[0], packet[1]]);
    let dest_port = u16::from_be_bytes([packet[2], packet[3]]);
    let seq = u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]);
    let ack = u32::from_be_bytes([packet[8], packet[9], packet[10], packet[11]]);
    let data_off = ((packet[12] >> 4) as usize) * 4;
    let flags = packet[13];
    
    let is_syn = flags & 0x02 != 0;
    let is_ack = flags & 0x10 != 0;
    let is_fin = flags & 0x01 != 0;
    
    let payload = if data_off < packet.len() { &packet[data_off..] } else { &[] };
    let payload_len = payload.len() as u32;

    if let Some(ref mut sockets) = *SOCKETS.lock() {
        for sock in sockets.iter_mut() {
            if sock.local_port == dest_port && sock.remote_ip == *src_ip && sock.remote_port == src_port {
                match sock.state {
                    TcpState::SynSent => {
                        if is_syn && is_ack {
                            sock.ack = seq.wrapping_add(1);
                            sock.state = TcpState::Established;
                            // Send ACK
                            send_tcp_packet(
                                &sock.remote_ip, &sock.remote_mac,
                                sock.local_port, sock.remote_port,
                                sock.seq, sock.ack, 0x10, &[]
                            );
                        }
                    }
                    TcpState::Established => {
                        if payload_len > 0 {
                            if seq == sock.ack {
                                sock.rx_buffer.extend_from_slice(payload);
                                sock.ack = sock.ack.wrapping_add(payload_len);
                            }
                            // Send ACK
                            send_tcp_packet(
                                &sock.remote_ip, &sock.remote_mac,
                                sock.local_port, sock.remote_port,
                                sock.seq, sock.ack, 0x10, &[]
                            );
                        }
                        if is_fin {
                            sock.ack = sock.ack.wrapping_add(1);
                            // Send FIN-ACK
                            send_tcp_packet(
                                &sock.remote_ip, &sock.remote_mac,
                                sock.local_port, sock.remote_port,
                                sock.seq, sock.ack, 0x11, &[]
                            );
                            sock.seq = sock.seq.wrapping_add(1);
                            sock.state = TcpState::Closed;
                        }
                    }
                    TcpState::FinWait => {
                        if is_fin {
                            sock.ack = sock.ack.wrapping_add(1);
                            send_tcp_packet(
                                &sock.remote_ip, &sock.remote_mac,
                                sock.local_port, sock.remote_port,
                                sock.seq, sock.ack, 0x10, &[]
                            );
                            sock.state = TcpState::Closed;
                        } else if is_ack && payload_len == 0 {
                            // Waiting for FIN
                        }
                    }
                    _ => {}
                }
                return;
            }
        }
    }
}

pub fn connect(ip: [u8; 4], port: u16) -> Result<usize, &'static str> {
    if SOCKETS.lock().is_none() {
        init();
    }
    
    let mut sock_idx = None;
    if let Some(ref mut sockets) = *SOCKETS.lock() {
        for (i, sock) in sockets.iter_mut().enumerate() {
            if sock.state == TcpState::Closed {
                sock.state = TcpState::SynSent;
                sock.remote_ip = ip;
                sock.remote_port = port;
                sock.remote_mac = [0xFF; 6]; // Assume gateway broadcast for now
                sock.seq = crate::ik::timer::ticks() as u32;
                sock.ack = 0;
                sock.rx_buffer.clear();
                sock_idx = Some(i);
                
                // Send SYN
                send_tcp_packet(
                    &sock.remote_ip, &sock.remote_mac,
                    sock.local_port, sock.remote_port,
                    sock.seq, sock.ack, 0x02, &[]
                );
                sock.seq = sock.seq.wrapping_add(1);
                break;
            }
        }
    }
    
    let idx = sock_idx.ok_or("No free sockets")?;
    
    // Wait for Established
    let start = crate::ik::timer::ticks();
    loop {
        crate::net::poll();
        if let Some(ref sockets) = *SOCKETS.lock() {
            if sockets[idx].state == TcpState::Established {
                return Ok(idx);
            }
        }
        if crate::ik::timer::ticks() - start > 500 {
            if let Some(ref mut sockets) = *SOCKETS.lock() {
                sockets[idx].state = TcpState::Closed;
            }
            return Err("Connection timeout");
        }
        yield_now();
    }
}

pub fn send(idx: usize, data: &[u8]) -> Result<(), &'static str> {
    let mut info = None;
    if let Some(ref mut sockets) = *SOCKETS.lock() {
        if sockets[idx].state != TcpState::Established {
            return Err("Socket not established");
        }
        let sock = &mut sockets[idx];
        info = Some((sock.remote_ip, sock.remote_mac, sock.local_port, sock.remote_port, sock.seq, sock.ack));
        sock.seq = sock.seq.wrapping_add(data.len() as u32);
    }
    
    if let Some((ip, mac, sport, dport, seq, ack)) = info {
        // Send PSH+ACK
        send_tcp_packet(&ip, &mac, sport, dport, seq, ack, 0x18, data);
        Ok(())
    } else {
        Err("Invalid socket")
    }
}

pub fn recv(idx: usize, block: bool) -> Result<Vec<u8>, &'static str> {
    let start = crate::ik::timer::ticks();
    loop {
        crate::net::poll();
        if let Some(ref mut sockets) = *SOCKETS.lock() {
            if !sockets[idx].rx_buffer.is_empty() {
                let data = sockets[idx].rx_buffer.clone();
                sockets[idx].rx_buffer.clear();
                return Ok(data);
            }
            if sockets[idx].state == TcpState::Closed || sockets[idx].state == TcpState::FinWait {
                return Ok(Vec::new()); // EOF
            }
        }
        if !block {
            return Ok(Vec::new());
        }
        if crate::ik::timer::ticks() - start > 500 {
            return Err("Recv timeout");
        }
        yield_now();
    }
}

pub fn close(idx: usize) {
    let mut info = None;
    if let Some(ref mut sockets) = *SOCKETS.lock() {
        let sock = &mut sockets[idx];
        if sock.state == TcpState::Established {
            sock.state = TcpState::FinWait;
            info = Some((sock.remote_ip, sock.remote_mac, sock.local_port, sock.remote_port, sock.seq, sock.ack));
            sock.seq = sock.seq.wrapping_add(1);
        } else {
            sock.state = TcpState::Closed;
        }
    }
    
    if let Some((ip, mac, sport, dport, seq, ack)) = info {
        // Send FIN+ACK
        send_tcp_packet(&ip, &mac, sport, dport, seq, ack, 0x11, &[]);
    }
}
