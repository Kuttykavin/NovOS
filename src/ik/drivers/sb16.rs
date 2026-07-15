use crate::net::pci::{inb, outb};
use crate::speaker::wait;

const DSP_RESET: u16 = 0x226;
const DSP_READ: u16 = 0x22A;
const DSP_WRITE: u16 = 0x22C;
const DSP_READ_STATUS: u16 = 0x22E;
const DSP_ACK_16BIT: u16 = 0x22F;

pub fn init() -> bool {
    unsafe {
        outb(DSP_RESET, 1);
        wait(3);
        outb(DSP_RESET, 0);

        for _ in 0..100 {
            if (inb(DSP_READ_STATUS) & 0x80) != 0 {
                if inb(DSP_READ) == 0xAA {
                    return true;
                }
            }
            wait(1);
        }
    }
    false
}

fn write_dsp(val: u8) {
    unsafe {
        while (inb(DSP_WRITE) & 0x80) != 0 {}
        outb(DSP_WRITE, val);
    }
}

// We hardcode the DMA buffer to 0x300000 (3MB mark).
// This is perfectly 128KB aligned (0x300000 % 131072 == 0),
// which completely bypasses the 16-bit ISA DMA page boundary bug.
const DMA_BUF_ADDR: u32 = 0x300000;

static mut AUDIO_DATA: &[u8] = &[];
static mut AUDIO_CURSOR: usize = 0;
static mut HALF_TOGGLE: u32 = 0;

pub fn play_pcm(data: &'static [u8]) {
    unsafe {
        AUDIO_DATA = data;
        AUDIO_CURSOR = 0;
        HALF_TOGGLE = 0;
    }

    // Fill both halves (128KB total) of the DMA buffer initially.
    let initial_len = core::cmp::min(data.len(), 131072);
    unsafe {
        core::ptr::copy_nonoverlapping(data.as_ptr(), DMA_BUF_ADDR as *mut u8, initial_len);
        AUDIO_CURSOR += initial_len;
        
        // If the audio is shorter than 128KB, pad with zeroes to prevent garbage noise.
        if initial_len < 131072 {
            core::ptr::write_bytes((DMA_BUF_ADDR as *mut u8).add(initial_len), 0, 131072 - initial_len);
        }
    }
    
    // 1. Setup 16-bit DMA (Channel 5) to loop infinitely over the ENTIRE 128KB buffer
    crate::ik::drivers::dma::start_transfer_16(5, DMA_BUF_ADDR, 131072);

    // 2. Turn on speaker
    write_dsp(0xD1);

    // 3. Set Sample Rate to 44100 Hz
    let rate: u16 = 44100;
    write_dsp(0x41);
    write_dsp((rate >> 8) as u8); // High byte (0xAC)
    write_dsp((rate & 0xFF) as u8); // Low byte (0x44)

    // 4. Start 16-bit Auto-Init DMA Transfer (Command 0xB6)
    // We set the BLOCK SIZE to 64KB (32768 samples) so it interrupts HALFWAY.
    let block_size_bytes = 65536;
    let samples = block_size_bytes / 2;
    let count = samples - 1;
    write_dsp(0xB6); 
    write_dsp(0x10); // Mode: 0x10 = Signed, Mono
    write_dsp((count & 0xFF) as u8); // Length Low
    write_dsp(((count >> 8) & 0xFF) as u8); // Length High
}

pub fn stop() {
    write_dsp(0xD3);
}

pub fn handle_interrupt() {
    unsafe {
        inb(DSP_ACK_16BIT); // Acknowledge DSP interrupt
        
        // Refill the half that just finished playing.
        // If HALF_TOGGLE is 0, the DSP just finished playing the first 64KB (and is now playing the second 64KB).
        // So we must refill the FIRST 64KB (offset 0).
        let offset = HALF_TOGGLE * 65536;
        let dest = (DMA_BUF_ADDR + offset) as *mut u8;
        
        let remaining = AUDIO_DATA.len().saturating_sub(AUDIO_CURSOR);
        
        if remaining >= 65536 {
            // We have enough data to fill the 64KB half
            core::ptr::copy_nonoverlapping(AUDIO_DATA.as_ptr().add(AUDIO_CURSOR), dest, 65536);
            AUDIO_CURSOR += 65536;
        } else {
            // Reached the end of the file!
            // Copy whatever is left...
            if remaining > 0 {
                core::ptr::copy_nonoverlapping(AUDIO_DATA.as_ptr().add(AUDIO_CURSOR), dest, remaining);
            }
            // And loop back to the beginning to fill the rest!
            AUDIO_CURSOR = 0;
            let wrap_amount = 65536 - remaining;
            core::ptr::copy_nonoverlapping(AUDIO_DATA.as_ptr(), dest.add(remaining), wrap_amount);
            AUDIO_CURSOR += wrap_amount;
        }
        
        // Toggle the half for the next interrupt
        HALF_TOGGLE = 1 - HALF_TOGGLE;
    }
}
