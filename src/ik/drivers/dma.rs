use crate::net::pci::outb;

// 8-bit DMA (Controller 1)
const DMA1_MASK_REG: u16 = 0x0A;
const DMA1_MODE_REG: u16 = 0x0B;
const DMA1_FLIP_FLOP: u16 = 0x0C;
const DMA1_CHANNEL1_ADDR: u16 = 0x02;
const DMA1_CHANNEL1_COUNT: u16 = 0x03;
const DMA_PAGE_REG_CH1: u16 = 0x83;

// 16-bit DMA (Controller 2)
const DMA2_MASK_REG: u16 = 0xD4;
const DMA2_MODE_REG: u16 = 0xD6;
const DMA2_FLIP_FLOP: u16 = 0xD8;
const DMA2_CHANNEL5_ADDR: u16 = 0xC4;
const DMA2_CHANNEL5_COUNT: u16 = 0xC6;
const DMA_PAGE_REG_CH5: u16 = 0x8B;

pub fn start_transfer(channel: u8, phys_addr: u32, length: u32) {
    if channel != 1 { return; }

    let count = length - 1;
    let page = (phys_addr >> 16) as u8;
    let offset = (phys_addr & 0xFFFF) as u16;

    unsafe {
        outb(DMA1_MASK_REG, 0x04 | channel);
        outb(DMA1_FLIP_FLOP, 0x00);
        outb(DMA1_MODE_REG, 0x59);
        outb(DMA1_FLIP_FLOP, 0x00);
        outb(DMA1_CHANNEL1_ADDR, (offset & 0xFF) as u8);
        outb(DMA1_CHANNEL1_ADDR, ((offset >> 8) & 0xFF) as u8);
        outb(DMA_PAGE_REG_CH1, page);
        outb(DMA1_FLIP_FLOP, 0x00);
        outb(DMA1_CHANNEL1_COUNT, (count & 0xFF) as u8);
        outb(DMA1_CHANNEL1_COUNT, ((count >> 8) & 0xFF) as u8);
        outb(DMA1_MASK_REG, channel);
    }
}

pub fn start_transfer_16(channel: u8, phys_addr: u32, length_bytes: u32) {
    if channel != 5 { return; }

    // For 16-bit DMA, length is in WORDS (16-bit)
    let words = length_bytes / 2;
    let count = words - 1;

    // The physical address must be shifted by 1 because the 16-bit DMA controller
    // uses bit 1..16 for offset. The page register takes bits 17..23.
    // Wait, on PC architecture, page register is bits 16..23.
    // Address offset written to base address register is (phys_addr >> 1) & 0xFFFF.
    let page = (phys_addr >> 16) as u8;
    let offset = ((phys_addr >> 1) & 0xFFFF) as u16;

    let ch = channel - 4; // Channel 5 -> internal ch 1

    unsafe {
        // 1. Mask channel
        outb(DMA2_MASK_REG, 0x04 | ch);

        // 2. Clear flip-flop
        outb(DMA2_FLIP_FLOP, 0x00);

        // 3. Set mode (Single Transfer, Inc, Auto-init, Read, Ch 1)
        outb(DMA2_MODE_REG, 0x59); // 0101 1001

        // 4. Set Offset Address (low byte then high byte)
        outb(DMA2_FLIP_FLOP, 0x00);
        outb(DMA2_CHANNEL5_ADDR, (offset & 0xFF) as u8);
        outb(DMA2_CHANNEL5_ADDR, ((offset >> 8) & 0xFF) as u8);

        // 5. Set Page
        outb(DMA_PAGE_REG_CH5, page);

        // 6. Set Count in WORDS (low byte then high byte)
        outb(DMA2_FLIP_FLOP, 0x00);
        outb(DMA2_CHANNEL5_COUNT, (count & 0xFF) as u8);
        outb(DMA2_CHANNEL5_COUNT, ((count >> 8) & 0xFF) as u8);

        // 7. Unmask channel
        outb(DMA2_MASK_REG, ch);
    }
}
