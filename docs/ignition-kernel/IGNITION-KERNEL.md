# Ignition Kernel (IK)

## Overview

The Ignition Kernel is the foundational micro-layer of NovOS. It is responsible for bringing the system to life from bare metal, providing core abstractions (memory, preemptive scheduling, basic I/O), and bootstrapping the higher-level environments like the NovOS Communication Layer (NCL) and the NovDesktop Environment.

It sits strictly at the bottom of the NovOS architecture stack. The kernel itself has no knowledge of graphical user interfaces, desktops, or advanced networking protocols.

## Architecture & Boot Sequence

The Initialization sequence (defined in `ik::boot`) runs as follows:

1. **Hardware Initialization** 
   - Bootloader hands off to `boot.s`.
   - Setup early drivers (`serial`, `vga`) for logging.
   
2. **Boot Info Parsing**
   - Read multiboot2 tags (memory maps, framebuffer details) via `ik::multiboot2`.

3. **Memory Management**
   - Initialize heap allocation (`ik::memory`).
   - Setup virtual memory and page tables (`ik::vmem`).

4. **Hardware & Interrupts**
   - Configure IDT, IRQ lines, PIC/APIC (`ik::interrupts`).
   - Initialize base hardware (SB16, Mouse, USB, ATA).

5. **Task Management**
   - Initialize process table, spawn `idle` and `init` processes (`ik::process`).
   - Prepare SYSCALL MSR / INT 0x80 (`ik::syscall`).

6. **Handoff**
   - Return to `main.rs` to start higher-level services (NCL, VFS, NovDesktop).
   - Enable preemptive scheduler (`ik::scheduler::enable()`).

## Directory Structure (`src/ik/`)

- `boot.s` - Assembly entry point
- `multiboot2.rs` - Multiboot2 parser
- `memory/` - Global allocator, physical frame tracking
- `vmem/` - Page tables and CR3 management
- `interrupts/` - IDT and hardware IRQ routing
- `process/` - Process manager, thread tracking
- `scheduler/` - Preemptive round-robin scheduler
- `syscall/` - Syscall handlers
- `elf/` - ELF executable loader
- `drivers/` - Low-level device drivers (VGA, Serial, ATA, Mouse, Keyboard, DMA, SB16, Framebuffer)
- `capability.rs` - Token-based capability matrix for security
- `timer.rs` - System ticks and RTC
- `panic.rs` - Kernel panic handler

## Module Boundary Rules

1. **Strict Isolation**: `ik/` components MUST NOT import any module outside of `ik/`.
2. **Namespace Stability**: External subsystems (like `src/ui` or `src/apps`) must use `crate::ik::[module]` rather than trying to alias or redefine kernel paths.
3. **No GUI Logic**: The kernel handles the framebuffer memory, but *drawing* (UI, Desktop, Notifications) is exclusively handled by `src/ui/` and `src/wm/`.

## Author
NovOS Engineering 
*Last Updated: M8.5 (Ignition Refactor)*
