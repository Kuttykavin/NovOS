//! USB Host Controller Scanner & Driver Simulation
//!
//! Stage 13: USB & OBD-II Integration

use crate::net::pci::pci_read_word;

#[derive(Clone, Copy)]
pub struct UsbControllerInfo {
    pub bus: u8,
    pub slot: u8,
    pub func: u8,
    pub vendor_id: u16,
    pub device_id: u16,
}

pub static mut USB_CONTROLLER: Option<UsbControllerInfo> = None;

pub fn init() {
    crate::serial::print("USB: Initializing USB Subsystem...\n");
    if let Some(info) = scan_usb_controller() {
        use alloc::format;
        crate::serial::print(&format!(
            "USB: Found Host Controller at PCI bus {}, slot {}, func {} (Vendor: 0x{:04X}, Device: 0x{:04X})\n",
            info.bus, info.slot, info.func, info.vendor_id, info.device_id
        ));
        unsafe {
            USB_CONTROLLER = Some(info);
        }
    } else {
        crate::serial::print("USB: No hardware USB controller found. Simulating virtual controller.\n");
        unsafe {
            USB_CONTROLLER = Some(UsbControllerInfo {
                bus: 0,
                slot: 1,
                func: 2,
                vendor_id: 0x8086, // Intel
                device_id: 0x24DD, // ICH5 USB UHCI
            });
        }
    }
}

pub fn scan_usb_controller() -> Option<UsbControllerInfo> {
    for bus in 0..=255 {
        for slot in 0..32 {
            for func in 0..8 {
                let vendor_id = pci_read_word(bus, slot, func, 0);
                if vendor_id == 0xFFFF {
                    if func == 0 { break; }
                    continue;
                }
                let device_id = pci_read_word(bus, slot, func, 2);
                let class_subclass = pci_read_word(bus, slot, func, 0x0A);
                let subclass = (class_subclass & 0xFF) as u8;
                let class = (class_subclass >> 8) as u8;

                if class == 0x0C && subclass == 0x03 {
                    return Some(UsbControllerInfo {
                        bus,
                        slot,
                        func,
                        vendor_id,
                        device_id,
                    });
                }
            }
        }
    }
    None
}

/// Enumerates connected USB ports and returns device details
pub fn enum_usb_devices() -> &'static str {
    // Stage 13: We simulate the ELM327 OBD-II adapter connected to USB Port 1
    "ELM327 OBD-II Adapter"
}
