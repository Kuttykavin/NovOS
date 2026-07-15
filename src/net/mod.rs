//! Network Subsystem for NovOS
//!
//! Glues the PCI scanner, RTL8139 driver, and UDP/IP stack together,
//! exposing global statistics and a periodic hardware polling routine.

pub mod pci;
pub mod rtl8139;
pub mod stack;
pub mod dhcp;
pub mod icmp;
pub mod dns;
pub mod tcp;
pub mod http;

use spin::Mutex;
use rtl8139::Rtl8139;

pub struct NetStats {
    pub packets: u32,
}

pub static DRIVER: Mutex<Option<Rtl8139>> = Mutex::new(None);
pub static NET_STATS_TX: Mutex<NetStats> = Mutex::new(NetStats { packets: 0 });
pub static NET_STATS_RX: Mutex<NetStats> = Mutex::new(NetStats { packets: 0 });
pub static NET_IP: Mutex<[u8; 4]> = Mutex::new([0, 0, 0, 0]);
pub static NET_GATEWAY: Mutex<[u8; 4]> = Mutex::new([0, 0, 0, 0]);
pub static NET_DNS: Mutex<[u8; 4]> = Mutex::new([8, 8, 8, 8]); // Fallback DNS
pub static NET_MAC: Mutex<[u8; 6]> = Mutex::new([0; 6]);

/// Initialize the network subsystem
pub fn init() {
    crate::serial::print("NET: Initializing network subsystem...\n");

    // Scan for RTL8139 (Vendor 0x10EC, Device 0x8139)
    if let Some((bus, slot, func, io_port)) = pci::find_device(0x10EC, 0x8139) {
        use alloc::format;
        crate::serial::print(&format!(
            "NET: Found RTL8139 at PCI bus {}, slot {}, func {}. I/O base: 0x{:04X}\n",
            bus, slot, func, io_port
        ));

        // Create and initialize driver
        let mut driver = Rtl8139::new(io_port);
        driver.init();

        // Save MAC address
        *NET_MAC.lock() = driver.mac;
        
        crate::serial::print(&format!(
            "NET: Hardware MAC address: {:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}\n",
            driver.mac[0], driver.mac[1], driver.mac[2],
            driver.mac[3], driver.mac[4], driver.mac[5]
        ));

        *DRIVER.lock() = Some(driver);
        crate::serial::print("NET: RTL8139 Ethernet Controller online.\n");

        // Kick off DHCP discovery
        dhcp::discover();

    } else {
        crate::serial::print("Warning: No RTL8139 network card detected on the PCI bus.\n");
    }
}

/// Periodically poll the network card for incoming packets
pub fn poll() {
    let mut driver_opt = DRIVER.lock();
    if let Some(ref mut driver) = *driver_opt {
        // Read up to 8 packets per poll to keep the ring buffer clean
        for _ in 0..8 {
            if let Some(packet) = driver.receive_packet() {
                NET_STATS_RX.lock().packets += 1;
                stack::handle_packet(&packet);
            } else {
                break;
            }
        }
    }
}
