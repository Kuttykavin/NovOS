//! RTL8139 Ethernet Controller Driver
//!
//! Provides support for power-up, soft-reset, circular packet ring buffer receive, and multi-descriptor packet transmit.

use alloc::vec::Vec;
use super::pci::{inb, outb, inw, outw, inl, outl};

pub struct Rtl8139 {
    pub io_port: u16,
    pub rx_buffer: Vec<u8>,
    pub mac: [u8; 6],
    pub rx_offset: usize,
    pub tx_cur: usize,
}

impl Rtl8139 {
    pub fn new(io_port: u16) -> Self {
        Self {
            io_port,
            rx_buffer: alloc::vec![0; 8192 + 16 + 2048],
            mac: [0; 6],
            rx_offset: 0,
            tx_cur: 0,
        }
    }

    /// Power on and initialize the network card
    pub fn init(&mut self) {
        unsafe {
            // 1. Power on: Wake up card by writing 0x00 to Config1 (0x52)
            outb(self.io_port + 0x52, 0x00);

            // 2. Software Reset: Write 0x10 to Command (0x37), wait for RST to clear
            outb(self.io_port + 0x37, 0x10);
            let mut timeout = 0;
            while (inb(self.io_port + 0x37) & 0x10) != 0 {
                timeout += 1;
                if timeout > 100_000 {
                    crate::serial::print("RTL8139: Reset timed out\n");
                    break;
                }
            }

            // 3. Write physical address of rx_buffer to RBSTART (0x30)
            let rx_addr = self.rx_buffer.as_ptr() as u32;
            outl(self.io_port + 0x30, rx_addr);

            // 4. Set RCR (Receive Configuration Register) to 0x8F (AAP | APM | AM | AB | WRAP)
            // Accept all matching MACs, Multicasts, Broadcasts, and wrap buffers
            outl(self.io_port + 0x44, 0x8F);

            // 5. Read MAC address from configuration space (registers 0x00..0x05)
            for i in 0..6 {
                self.mac[i] = inb(self.io_port + i as u16);
            }

            // 6. Enable Receiver and Transmitter in Command register (0x37)
            // RE | TE = 0x08 | 0x04 = 0x0C
            outb(self.io_port + 0x37, 0x0C);

            // 7. Enable Transmit OK and Receive OK interrupts in IMR (0x3C)
            // TOK | ROK = 0x0004 | 0x0001 = 0x0005
            outw(self.io_port + 0x3C, 0x0005);
        }
    }

    /// Transmit a raw Ethernet frame
    pub fn send_packet(&mut self, data: &[u8]) {
        unsafe {
            let desc = self.tx_cur;
            // Write physical address (pointer) of data to Transmit Start Address descriptor
            outl(self.io_port + 0x10 + (desc * 4) as u16, data.as_ptr() as u32);
            // Write size and clear status bits to Transmit Status descriptor
            // Bit 0-12: size, bit 13: own bit (0 = start transmission)
            outl(self.io_port + 0x20 + (desc * 4) as u16, data.len() as u32);

            // Cycle descriptor
            self.tx_cur = (self.tx_cur + 1) % 4;
        }
    }

    /// Retrieve an incoming Ethernet frame from the ring buffer
    pub fn receive_packet(&mut self) -> Option<Vec<u8>> {
        unsafe {
            // Check CR bit 0 (Buffer Empty)
            let cr = inb(self.io_port + 0x37);
            if (cr & 0x01) != 0 {
                return None;
            }

            let offset = self.rx_offset;
            // The status & length are written by the card as 16-bit integers
            let status = u16::from_le_bytes([
                self.rx_buffer[offset],
                self.rx_buffer[offset + 1],
            ]);
            let len = u16::from_le_bytes([
                self.rx_buffer[offset + 2],
                self.rx_buffer[offset + 3],
            ]) as usize;

            if status == 0 || len == 0 {
                return None;
            }

            // Status bit 0 is ROK (Receive OK)
            // Extract packet: len includes the 4-byte CRC, so actual payload is len - 4
            let packet_len = len.saturating_sub(4);
            let mut packet = Vec::with_capacity(packet_len);
            for i in 0..packet_len {
                let idx = (offset + 4 + i) % 8192;
                packet.push(self.rx_buffer[idx]);
            }

            // Update rx_offset: align to 4 bytes boundary
            self.rx_offset = (offset + len + 4 + 3) & !3;
            if self.rx_offset >= 8192 {
                self.rx_offset %= 8192;
            }

            // Write Current Address of Packet Read (CAPR) register
            // CAPR points to the offset where the next read should occur minus 16
            let capr = (self.rx_offset as i16 - 0x10) as u16;
            outw(self.io_port + 0x38, capr);

            Some(packet)
        }
    }
}
