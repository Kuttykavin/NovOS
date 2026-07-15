//! NovOS Interrupt Descriptor Table (IDT) + Context Switching
//!
//! The timer IRQ (IRQ0) is the heart of preemptive multitasking.
//! Every tick it:
//!   1. Saves the full CPU state of the current task onto its kernel stack
//!   2. Calls the scheduler to pick the next task
//!   3. Restores the saved CPU state of the next task
//!   4. Returns with iretq — which jumps to wherever the next task left off
//!
//! This is real preemptive context switching.

use core::arch::{asm, naked_asm};

// ── IDT structures ────────────────────────────────────────────────────────────

#[derive(Clone, Copy)]
#[repr(C, packed)]
struct IdtEntry {
    offset_low:  u16,
    selector:    u16,
    ist:         u8,
    type_attr:   u8,
    offset_mid:  u16,
    offset_high: u32,
    zero:        u32,
}

impl IdtEntry {
    const fn missing() -> Self {
        IdtEntry {
            offset_low: 0, selector: 0, ist: 0,
            type_attr: 0, offset_mid: 0,
            offset_high: 0, zero: 0,
        }
    }

    fn set_handler(&mut self, handler: u64) {
        self.offset_low  = handler as u16;
        self.offset_mid  = (handler >> 16) as u16;
        self.offset_high = (handler >> 32) as u32;
        self.selector    = 0x08;   // kernel code segment
        self.ist         = 0;
        self.type_attr   = 0x8E;   // present, DPL=0, interrupt gate
        self.zero        = 0;
    }
}

static mut IDT: [IdtEntry; 256] = [IdtEntry::missing(); 256];

#[repr(C, packed)]
struct IdtPtr {
    limit: u16,
    base:  u64,
}

// ── TSS (Task State Segment) ──────────────────────────────────────────────────
//
// Required for Ring 3 → Ring 0 transitions.
// When a user-space process triggers an interrupt, the CPU uses RSP0
// from the TSS as the kernel stack pointer.

#[repr(C, packed)]
struct Tss {
    reserved0:  u32,
    rsp0:       u64,   // kernel stack for Ring 0
    rsp1:       u64,
    rsp2:       u64,
    reserved1:  u64,
    ist1:       u64,   // interrupt stack table entries
    ist2:       u64,
    ist3:       u64,
    ist4:       u64,
    ist5:       u64,
    ist6:       u64,
    ist7:       u64,
    reserved2:  u64,
    reserved3:  u16,
    iopb:       u16,
}

impl Tss {
    const fn new() -> Self {
        Tss {
            reserved0: 0, rsp0: 0, rsp1: 0, rsp2: 0,
            reserved1: 0,
            ist1: 0, ist2: 0, ist3: 0, ist4: 0,
            ist5: 0, ist6: 0, ist7: 0,
            reserved2: 0, reserved3: 0, iopb: 0,
        }
    }
}

static mut TSS: Tss = Tss::new();

// Kernel interrupt stack (16KB) used when Ring 3 → Ring 0
static mut KERNEL_ISR_STACK: [u8; 16 * 1024] = [0; 16 * 1024];

// ── GDT with TSS descriptor ───────────────────────────────────────────────────
//
// We extend the GDT to include a TSS descriptor.
// Index: 0=null, 1=kernel code, 2=kernel data, 3=user code, 4=user data, 5+6=TSS

#[repr(C, align(16))]
struct Gdt {
    entries: [u64; 8],
}

static mut GDT: Gdt = Gdt {
    entries: [
        0x0000_0000_0000_0000, // 0: null
        0x00AF_9A00_0000_FFFF, // 1: kernel code (64-bit, ring 0)
        0x00CF_9200_0000_FFFF, // 2: kernel data (ring 0)
        0x00AF_FA00_0000_FFFF, // 3: user code   (64-bit, ring 3) — DPL=3
        0x00CF_F200_0000_FFFF, // 4: user data   (ring 3)         — DPL=3
        0,                     // 5: TSS low  (filled at runtime)
        0,                     // 6: TSS high (filled at runtime)
        0,                     // 7: reserved
    ],
};

#[repr(C, packed)]
struct GdtPtr {
    limit: u16,
    base:  u64,
}

unsafe fn install_tss() {
    let tss_addr = &TSS as *const Tss as u64;
    let tss_size = (core::mem::size_of::<Tss>() - 1) as u64;

    // TSS descriptor is 16 bytes (two u64 slots)
    // Low 64 bits:
    //   [15:0]  limit[15:0]
    //   [39:16] base[23:0]
    //   [43:40] type = 0b1001 (64-bit TSS available)
    //   [44]    0 (system segment)
    //   [46:45] DPL = 0
    //   [47]    present = 1
    //   [51:48] limit[19:16]
    //   [52]    AVL
    //   [53]    0
    //   [54]    0
    //   [55]    granularity = 0
    //   [63:56] base[31:24]
    let low: u64 =
          (tss_size & 0xFFFF)
        | ((tss_addr & 0xFF_FFFF) << 16)
        | (0x89u64 << 40)          // P=1, type=TSS available
        | (((tss_size >> 16) & 0xF) << 48)
        | (((tss_addr >> 24) & 0xFF) << 56);

    // High 64 bits: base[63:32] in bits [31:0]
    let high: u64 = (tss_addr >> 32) & 0xFFFF_FFFF;

    GDT.entries[5] = low;
    GDT.entries[6] = high;

    // Set RSP0 in TSS to our kernel interrupt stack
    TSS.rsp0 = KERNEL_ISR_STACK.as_ptr().add(KERNEL_ISR_STACK.len()) as u64;

    // Load GDT
    let gdt_ptr = GdtPtr {
        limit: (core::mem::size_of::<Gdt>() - 1) as u16,
        base:  &GDT as *const Gdt as u64,
    };
    asm!("lgdt [{}]", in(reg) &gdt_ptr, options(nostack));

    // Load TSS selector (index 5, RPL=0, TI=0 → 5*8 = 0x28)
    asm!("ltr ax", in("ax") 0x28u16, options(nostack));
}

// ── Init ──────────────────────────────────────────────────────────────────────

pub fn init() {
    unsafe {
        // PIT channel 0 ~100Hz
        let divisor: u16 = 11932;
        outb(0x43, 0x36);
        outb(0x40, (divisor & 0xFF) as u8);
        outb(0x40, (divisor >> 8) as u8);

        // Install TSS + extended GDT
        install_tss();

        // Wire interrupt handlers
        IDT[0x20].set_handler(irq0_timer_stub as u64);
        IDT[0x21].set_handler(irq1_keyboard_stub as u64);
        IDT[0x2C].set_handler(irq12_mouse_stub as u64);
        IDT[0x25].set_handler(irq5_sb16_stub as u64);
        IDT[0x80].set_handler(int80_syscall_stub as u64); // INT 0x80 syscall
        IDT[8].set_handler(isr_double_fault_stub as u64);
        IDT[13].set_handler(isr_gpf_stub as u64);
        IDT[14].set_handler(isr_page_fault_stub as u64);

        // IDT gate for INT 0x80 needs DPL=3 so user space can call it
        IDT[0x80].type_attr = 0xEE; // present, DPL=3, interrupt gate

        let ptr = IdtPtr {
            limit: (core::mem::size_of::<[IdtEntry; 256]>() - 1) as u16,
            base:  IDT.as_ptr() as u64,
        };
        asm!("lidt [{}]", in(reg) &ptr, options(nostack, preserves_flags));

        remap_pic();

        asm!("sti", options(nostack));
    }
    crate::serial::print("Interrupts: IDT+TSS loaded, GDT extended, PIC remapped, STI\n");
}

unsafe fn remap_pic() {
    outb(0x20, 0x11); outb(0xA0, 0x11);
    outb(0x21, 0x20); outb(0xA1, 0x28);
    outb(0x21, 0x04); outb(0xA1, 0x02);
    outb(0x21, 0x01); outb(0xA1, 0x01);
    outb(0x21, 0xD8);           // unmask IRQ0,1,2,5
    outb(0xA1, 0b1110_1111);    // unmask IRQ12 (mouse)
}

pub unsafe fn send_eoi(irq: u8) {
    if irq >= 8 { outb(0xA0, 0x20); }
    outb(0x20, 0x20);
}

pub unsafe fn outb(port: u16, val: u8) {
    asm!("out dx, al", in("dx") port, in("al") val, options(nostack));
}

pub unsafe fn inb(port: u16) -> u8 {
    let mut val: u8;
    asm!("in al, dx", out("al") val, in("dx") port, options(nostack));
    val
}

/// Execute a closure without hardware interrupts.
/// Restores the interrupt flag to its previous state when done.
pub fn without_interrupts<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    let mut flags: u64;
    unsafe {
        core::arch::asm!(
            "pushfq",
            "pop {0}",
            "cli",
            out(reg) flags,
        );
    }
    let ret = f();
    if (flags & (1 << 9)) != 0 {
        unsafe { core::arch::asm!("sti") };
    }
    ret
}

// ── Saved register frame layout ───────────────────────────────────────────────
//
// When our timer stub runs, the stack looks like this (top to bottom):
//   [pushed by stub]   r15, r14, r13, r12, r11, r10, r9, r8
//                      rbp, rdi, rsi, rdx, rcx, rbx, rax
//   [pushed by CPU]    rip, cs, rflags, rsp, ss
//
// Total pushed by stub: 15 registers = 120 bytes
// CPU frame above that: 40 bytes
//
// We pass a pointer to this frame to the context switch function
// so it can save RSP and switch to the next task's stack.

#[repr(C)]
pub struct InterruptFrame {
    // Pushed by stub (in pop order, so listed here reversed):
    pub r15: u64, pub r14: u64, pub r13: u64, pub r12: u64,
    pub r11: u64, pub r10: u64, pub r9:  u64, pub r8:  u64,
    pub rbp: u64, pub rdi: u64, pub rsi: u64,
    pub rdx: u64, pub rcx: u64, pub rbx: u64, pub rax: u64,
    // Pushed by CPU on interrupt:
    pub rip:    u64,
    pub cs:     u64,
    pub rflags: u64,
    pub rsp:    u64,
    pub ss:     u64,
}

// ── Timer stub — the heart of preemptive multitasking ─────────────────────────
//
// This stub:
//  1. Saves ALL general-purpose registers
//  2. Passes RSP (pointing to the saved frame) to the Rust handler
//  3. The Rust handler calls the scheduler, which may change RSP
//     to point to a DIFFERENT task's saved frame
//  4. We pop the (potentially different) registers and iretq
//     — which jumps to the other task's RIP

#[unsafe(naked)]
unsafe extern "C" fn irq0_timer_stub() {
    naked_asm!(
        // Save all GP registers
        "push rax",
        "push rbx",
        "push rcx",
        "push rdx",
        "push rsi",
        "push rdi",
        "push rbp",
        "push r8",
        "push r9",
        "push r10",
        "push r11",
        "push r12",
        "push r13",
        "push r14",
        "push r15",

        // Pass current RSP as argument (pointer to saved frame)
        "mov rdi, rsp",
        "call {handler}",
        "mov rsp, rax", // Update RSP with returned frame address

        // Restore GP registers (from whatever stack RSP now points to)
        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop r11",
        "pop r10",
        "pop r9",
        "pop r8",
        "pop rbp",
        "pop rdi",
        "pop rsi",
        "pop rdx",
        "pop rcx",
        "pop rbx",
        "pop rax",

        "iretq",
        handler = sym irq0_timer_handler,
    );
}

/// Called from the timer stub with `frame_rsp` = RSP pointing at the saved frame.
/// Saves the current task's RSP, picks the next task, loads its RSP.
/// Writing to the `frame_rsp` location changes which frame gets popped by iretq.
#[unsafe(naked)]
unsafe extern "C" fn irq0_timer_handler_switch() {
    // This is handled inline in the Rust function below via raw pointer manipulation.
    naked_asm!("ret");
}

extern "C" fn irq0_timer_handler(frame_rsp: u64) -> u64 {
    // 1. Increment system timer
    crate::timer::tick();

    // 2. Send EOI early so PIC doesn't block future IRQs during scheduling
    unsafe { send_eoi(0); }

    // 3. Ask the scheduler if it's time to switch
    if !crate::scheduler::tick() {
        return frame_rsp; // Same task continues — just restore the same frame
    }

    // 4. Save current task's RSP
    {
        let mut table = crate::ik::process::PROCESS_TABLE.lock();
        let cur_pid = table.current;
        if let Some(cur) = table.get_mut(cur_pid) {
            cur.regs.rsp = frame_rsp;
        }
    }

    // 5. Schedule — pick next task, update table.current
    crate::scheduler::schedule();

    // 6. Load next task's RSP
    let next_rsp = {
        let table = crate::ik::process::PROCESS_TABLE.lock();
        let next_pid = table.current;
        table.get(next_pid)
            .map(|p| p.regs.rsp)
            .unwrap_or(frame_rsp) // fallback: same task
    };

    if next_rsp != 0 {
        next_rsp
    } else {
        frame_rsp
    }
}

// ── Other interrupt stubs (unchanged) ─────────────────────────────────────────

#[unsafe(naked)]
unsafe extern "C" fn irq1_keyboard_stub() {
    naked_asm!(
        "push rax; push rbx; push rcx; push rdx",
        "push rsi; push rdi; push rbp",
        "push r8;  push r9;  push r10; push r11",
        "push r12; push r13; push r14; push r15",
        "call {handler}",
        "pop r15; pop r14; pop r13; pop r12",
        "pop r11; pop r10; pop r9;  pop r8",
        "pop rbp; pop rdi; pop rsi",
        "pop rdx; pop rcx; pop rbx; pop rax",
        "iretq",
        handler = sym irq1_keyboard_handler,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn irq12_mouse_stub() {
    naked_asm!(
        "push rax; push rbx; push rcx; push rdx",
        "push rsi; push rdi; push rbp",
        "push r8;  push r9;  push r10; push r11",
        "push r12; push r13; push r14; push r15",
        "call {handler}",
        "pop r15; pop r14; pop r13; pop r12",
        "pop r11; pop r10; pop r9;  pop r8",
        "pop rbp; pop rdi; pop rsi",
        "pop rdx; pop rcx; pop rbx; pop rax",
        "iretq",
        handler = sym irq12_mouse_handler,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn irq5_sb16_stub() {
    naked_asm!(
        "push rax; push rbx; push rcx; push rdx",
        "push rsi; push rdi; push rbp",
        "push r8;  push r9;  push r10; push r11",
        "push r12; push r13; push r14; push r15",
        "call {handler}",
        "pop r15; pop r14; pop r13; pop r12",
        "pop r11; pop r10; pop r9;  pop r8",
        "pop rbp; pop rdi; pop rsi",
        "pop rdx; pop rcx; pop rbx; pop rax",
        "iretq",
        handler = sym irq5_sb16_handler,
    );
}

/// INT 0x80 syscall entry — callable from user space (DPL=3)
#[unsafe(naked)]
unsafe extern "C" fn int80_syscall_stub() {
    naked_asm!(
        "push rax; push rbx; push rcx; push rdx",
        "push rsi; push rdi; push rbp",
        "push r8;  push r9;  push r10; push r11",
        "push r12; push r13; push r14; push r15",
        // syscall nr in rax → rdi (first arg)
        // args: rdi=arg0, rsi=arg1, rdx=arg2, r10=arg3, r8=arg4, r9=arg5
        // We need to rearrange: rax→rdi, old rdi→rsi, old rsi→rdx ...
        // Simpler: push args onto stack and call with C ABI
        "mov rdi, rax",
        // rsi already = arg0 (was rdi before push — but we pushed rdi, so reload)
        // For simplicity dispatch via the Rust handler directly:
        "call {handler}",
        "pop r15; pop r14; pop r13; pop r12",
        "pop r11; pop r10; pop r9;  pop r8",
        "pop rbp; pop rdi; pop rsi",
        "pop rdx; pop rcx; pop rbx; pop rax",
        "iretq",
        handler = sym int80_handler,
    );
}

extern "C" fn int80_handler(nr: u64) {
    // Basic dispatch — for now just log; full syscall wired via SYSCALL MSR
    let _ = nr;
}

#[unsafe(naked)]
unsafe extern "C" fn isr_double_fault_stub() {
    naked_asm!(
        "push rax",
        "call {handler}",
        "pop rax",
        "iretq",
        handler = sym isr_double_fault_handler,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn isr_gpf_stub() {
    naked_asm!(
        "push rax",
        "call {handler}",
        "pop rax",
        "iretq",
        handler = sym isr_gpf_handler,
    );
}

#[unsafe(naked)]
unsafe extern "C" fn isr_page_fault_stub() {
    naked_asm!(
        "push rax",
        "call {handler}",
        "pop rax",
        "iretq",
        handler = sym isr_page_fault_handler,
    );
}

// ── Actual handlers ───────────────────────────────────────────────────────────

extern "C" fn irq1_keyboard_handler() {
    crate::serial::print("K");
    if let Some(scancode) = crate::keyboard::read_scancode() {
        crate::keyboard::handle_scancode(scancode);
    }
    unsafe { send_eoi(1); }
}

extern "C" fn irq12_mouse_handler() {
    crate::serial::print("M");
    crate::mouse::handle_interrupt();
    unsafe { send_eoi(12); }
}

extern "C" fn isr_double_fault_handler() {
    crate::serial::print("[PANIC] Double Fault!\n");
    loop { unsafe { asm!("hlt"); } }
}

extern "C" fn isr_gpf_handler() {
    crate::serial::print("[PANIC] General Protection Fault!\n");
    loop { unsafe { asm!("hlt"); } }
}

extern "C" fn isr_page_fault_handler() {
    let cr2: u64;
    unsafe { asm!("mov {}, cr2", out(reg) cr2); }
    crate::serial::print("[PANIC] Page Fault at addr=");
    crate::serial::print_hex(cr2);
    crate::serial::print("\n");
    loop { unsafe { asm!("hlt"); } }
}

extern "C" fn irq5_sb16_handler() {
    unsafe {
        crate::sb16::handle_interrupt();
        send_eoi(5);
    }
}
