pub mod memory;
pub mod scheduler;
pub mod process;
pub mod syscall;
pub mod interrupts;
pub mod vmem;
pub mod elf;
pub mod capability;
pub mod timer;
pub mod multiboot2;
pub mod panic;
pub mod drivers;

pub fn boot(mb2_magic: u64, mb2_info: u64) {
    // 1. Initialize core hardware (Serial, VGA)
    drivers::serial::print("IK: Booting Ignition Kernel...\n");
    drivers::vga::print("Booting NovOS Ignition Kernel...\n");

    // 2. Parse boot info (memory map, framebuffer)
    if mb2_magic == multiboot2::MB2_MAGIC as u64 {
        multiboot2::parse(mb2_info);
    } else {
        drivers::serial::print("Warning: invalid multiboot2 magic\n");
    }

    // 3. Initialize Memory Subsystems
    memory::init();

    // 4. Initialize Hardware & Interrupts
    drivers::serial::print("IK: Initializing hardware...\n");
    interrupts::init();
    drivers::sb16::init();
    drivers::mouse::init();

    // 5. Initialize Task Management
    process::init();
    syscall::init();

    drivers::serial::print("IK: Boot sequence complete.\n");
}
