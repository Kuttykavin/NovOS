//! Multiboot2 info structure parser
//! Reads the framebuffer tag that GRUB fills in for us

pub const MB2_MAGIC: u32 = 0x36d76289;

/// Parse multiboot2 info and init framebuffer if tag found
pub fn parse(mb2_info: u64) {
    if mb2_info == 0 { return; }

    unsafe {
        let addr = mb2_info as usize;
        // First 8 bytes: total_size (u32) + reserved (u32)
        let total_size = *(addr as *const u32);

        let mut offset = 8usize;
        while offset < total_size as usize {
            let tag_addr = addr + offset;
            let tag_type = *(tag_addr as *const u32);
            let tag_size = *((tag_addr + 4) as *const u32);

            match tag_type {
                // Type 8 = framebuffer info
                8 => {
                    let fb_addr   = *((tag_addr + 8)  as *const u64);
                    let fb_pitch  = *((tag_addr + 16) as *const u32);
                    let fb_width  = *((tag_addr + 20) as *const u32);
                    let fb_height = *((tag_addr + 24) as *const u32);
                    let fb_bpp    = *((tag_addr + 28) as *const u8);

                    crate::serial::print("Framebuffer: found GRUB framebuffer tag\n");
                    crate::serial::print("FB addr: ");
                    crate::serial::print_hex(fb_addr);
                    crate::serial::print("\nFB size: ");
                    crate::serial::print_hex(fb_width as u64);
                    crate::serial::print("x");
                    crate::serial::print_hex(fb_height as u64);
                    crate::serial::print(" bpp=");
                    crate::serial::print_hex(fb_bpp as u64);
                    crate::serial::print("\n");

                    crate::framebuffer::FB.lock().init(
                        fb_addr, fb_width, fb_height, fb_pitch, fb_bpp
                    );
                }
                // Type 0 = end tag
                0 => break,
                _ => {}
            }

            // Tags are 8-byte aligned
            offset += ((tag_size as usize) + 7) & !7;
        }
    }
}
