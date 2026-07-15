//! NovOS System Call Interface
//!
//! This is the stable contract between user-space programs and the kernel.
//! Every syscall goes through one entry point (syscall_handler).
//!
//! Calling convention (x86_64 SYSCALL instruction):
//!   rax = syscall number
//!   rdi = arg0
//!   rsi = arg1
//!   rdx = arg2
//!   r10 = arg3
//!   r8  = arg4
//!   r9  = arg5
//!   Return value in rax (negative = error code)
//!
//! Error codes:
//!   -1  = EPERM   (permission denied)
//!   -2  = ENOENT  (not found)
//!   -9  = EBADF   (bad file descriptor)
//!   -12 = ENOMEM  (out of memory)
//!   -22 = EINVAL  (invalid argument)
//!   -38 = ENOSYS  (syscall not implemented)

use crate::ik::process::PROCESS_TABLE;

// ── Syscall Numbers ───────────────────────────────────────────────────────────

pub mod nr {
    // POSIX-compatible
    pub const READ:         u64 = 0;
    pub const WRITE:        u64 = 1;
    pub const OPEN:         u64 = 2;
    pub const CLOSE:        u64 = 3;
    pub const EXIT:         u64 = 4;
    pub const SPAWN:        u64 = 5;
    pub const GETPID:       u64 = 6;
    pub const GETPPID:      u64 = 7;
    pub const SLEEP:        u64 = 8;
    pub const YIELD:        u64 = 9;
    pub const KILL:         u64 = 10;
    pub const MMAP:         u64 = 11;
    pub const MUNMAP:       u64 = 12;
    pub const STAT:         u64 = 13;
    pub const MKDIR:        u64 = 14;
    pub const UNLINK:       u64 = 15;
    pub const GETTIME:      u64 = 16;

    // NovOS-specific (100+)
    pub const DRAW_PIXEL:   u64 = 100;
    pub const DRAW_RECT:    u64 = 101;
    pub const DRAW_STR:     u64 = 102;
    pub const SCREEN_SIZE:  u64 = 103;
    pub const FLIP:         u64 = 104;  // present framebuffer

    pub const SOUND_PLAY:   u64 = 110;
    pub const SOUND_STOP:   u64 = 111;
    pub const SOUND_BEEP:   u64 = 112;

    pub const OBD_CONNECT:  u64 = 120;
    pub const OBD_READ_PID: u64 = 121;
    pub const OBD_GET_DTCS: u64 = 122;
    pub const OBD_CLEAR:    u64 = 123;

    pub const MEM_STATS:    u64 = 130;
    pub const PROC_LIST:    u64 = 131;

    pub const NOV_ASK:      u64 = 140;  // NOV AI query
    pub const NOV_DIAGNOSE: u64 = 141;  // OBD code lookup
}

// ── Error Codes ───────────────────────────────────────────────────────────────

pub const EPERM:   i64 = -1;
pub const ENOENT:  i64 = -2;
pub const EBADF:   i64 = -9;
pub const ENOMEM:  i64 = -12;
pub const EINVAL:  i64 = -22;
pub const ENOSYS:  i64 = -38;

// ── Syscall Dispatcher ────────────────────────────────────────────────────────

/// Main syscall handler — called from the SYSCALL/INT 0x80 entry point.
/// Returns the value to put in rax (negative = error).
#[no_mangle]
pub extern "C" fn syscall_handler(
    nr: u64,
    arg0: u64, arg1: u64, arg2: u64,
    arg3: u64, arg4: u64, arg5: u64,
) -> i64 {
    match nr {
        // ── Process ───────────────────────────────────────────────────────
        self::nr::GETPID => {
            PROCESS_TABLE.lock().current as i64
        }

        self::nr::GETPPID => {
            let pid = PROCESS_TABLE.lock().current;
            PROCESS_TABLE.lock().get(pid)
                .map(|p| p.parent as i64)
                .unwrap_or(ENOENT)
        }

        self::nr::EXIT => {
            let code = arg0 as i32;
            let pid  = PROCESS_TABLE.lock().current;
            crate::ik::process::kill(pid);
            crate::scheduler::yield_now();
            code as i64
        }

        self::nr::SPAWN => {
            // arg0 = pointer to name string (kernel-space only for now)
            // arg1 = entry point function pointer
            // Returns new PID or error
            let entry: fn() -> ! = unsafe { core::mem::transmute(arg1) };
            let name = unsafe {
                let ptr = arg0 as *const u8;
                core::str::from_utf8_unchecked(
                    core::slice::from_raw_parts(ptr, arg2 as usize)
                )
            };
            crate::ik::process::spawn_kernel(name, entry) as i64
        }

        self::nr::KILL => {
            let pid = arg0;
            let calling_pid = PROCESS_TABLE.lock().current;
            // Only kernel processes or parent can kill
            let is_kernel = PROCESS_TABLE.lock()
                .get(calling_pid)
                .map(|p| p.caps.is_kernel)
                .unwrap_or(false);
            if is_kernel || calling_pid == pid {
                crate::ik::process::kill(pid);
                0
            } else {
                EPERM
            }
        }

        self::nr::SLEEP => {
            crate::scheduler::sleep(arg0);
            0
        }

        self::nr::YIELD => {
            crate::scheduler::yield_now();
            0
        }

        self::nr::PROC_LIST => {
            // Returns number of processes (lines printed to serial for now)
            let lines = crate::ik::process::list();
            for line in &lines {
                crate::serial::print(line);
                crate::serial::print("\n");
            }
            lines.len() as i64
        }

        // ── Filesystem ────────────────────────────────────────────────────
        self::nr::OPEN => {
            let pid = PROCESS_TABLE.lock().current;
            let can_read = PROCESS_TABLE.lock().get(pid)
                .map(|p| p.caps.can_fs_read)
                .unwrap_or(false);
            if !can_read { return EPERM; }

            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            // Check file exists
            if crate::fs::resolve_path(path).is_some() { 0 } else { ENOENT }
        }

        self::nr::READ => {
            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            match crate::fs::read_file(path) {
                Ok(data) => data.len() as i64,
                Err(_)   => ENOENT,
            }
        }

        self::nr::WRITE => {
            let pid = PROCESS_TABLE.lock().current;
            let can_write = PROCESS_TABLE.lock().get(pid)
                .map(|p| p.caps.can_fs_write)
                .unwrap_or(false);
            if !can_write { return EPERM; }

            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            let data_ptr = arg2 as *const u8;
            let data_len = arg3 as usize;
            let data = unsafe { core::slice::from_raw_parts(data_ptr, data_len) };

            match crate::fs::write_file(path, data.to_vec()) {
                Ok(_)  => 0,
                Err(_) => EINVAL,
            }
        }

        self::nr::MKDIR => {
            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            match crate::fs::create_dir(path) {
                Ok(_)  => 0,
                Err(_) => EINVAL,
            }
        }

        self::nr::STAT => {
            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            if crate::fs::resolve_path(path).is_some() { 1 } else { ENOENT }
        }

        self::nr::UNLINK => {
            let path = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            match crate::fs::remove_node(path) {
                Ok(_)  => 0,
                Err(_) => ENOENT,
            }
        }

        // ── Graphics ──────────────────────────────────────────────────────
        self::nr::DRAW_PIXEL => {
            let x   = arg0 as u32;
            let y   = arg1 as u32;
            let col = arg2 as u32;
            crate::framebuffer::FB.lock().put_pixel(x, y, col);
            0
        }

        self::nr::DRAW_RECT => {
            let fb = crate::framebuffer::FB.lock();
            fb.fill_rect(arg0 as u32, arg1 as u32, arg2 as u32, arg3 as u32, arg4 as u32);
            0
        }

        self::nr::DRAW_STR => {
            let x   = arg0 as u32;
            let y   = arg1 as u32;
            let col = arg2 as u32;
            let s   = unsafe {
                let ptr = arg3 as *const u8;
                let len = arg4 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            let fb = crate::framebuffer::FB.lock();
            fb.draw_str(x, y, s, col, 0xFF_FF_FF_FF);
            0
        }

        self::nr::SCREEN_SIZE => {
            // Returns (width << 32 | height) packed into i64
            let fb = crate::framebuffer::FB.lock();
            ((fb.width as i64) << 32) | (fb.height as i64)
        }

        // ── Sound ─────────────────────────────────────────────────────────
        self::nr::SOUND_BEEP => {
            crate::speaker::beep();
            0
        }

        self::nr::SOUND_STOP => {
            crate::sb16::stop();
            0
        }

        // ── OBD-II ────────────────────────────────────────────────────────
        self::nr::OBD_CONNECT => {
            let pid = PROCESS_TABLE.lock().current;
            let can = PROCESS_TABLE.lock().get(pid)
                .map(|p| p.caps.can_obd)
                .unwrap_or(false);
            if !can { return EPERM; }

            match crate::obd::connect() {
                Ok(_)  => 0,
                Err(_) => EINVAL,
            }
        }

        self::nr::OBD_CLEAR => {
            crate::obd::clear_dtcs();
            0
        }

        // ── System Info ───────────────────────────────────────────────────
        self::nr::GETTIME => {
            crate::timer::ticks() as i64
        }

        self::nr::MEM_STATS => {
            let used = crate::ik::memory::heap_used() as i64;
            used
        }

        // ── NOV AI ────────────────────────────────────────────────────────
        self::nr::NOV_DIAGNOSE => {
            let code = unsafe {
                let ptr = arg0 as *const u8;
                let len = arg1 as usize;
                core::str::from_utf8_unchecked(core::slice::from_raw_parts(ptr, len))
            };
            if crate::nov::diagnose_code(code).is_some() { 1 } else { 0 }
        }

        _ => ENOSYS,
    }
}

/// Install the SYSCALL/INT 0x80 handler
/// For now we use INT 0x80 (simpler than SYSCALL MSR setup)
pub fn init() {
    // The IDT entry for INT 0x80 is set in interrupts/mod.rs
    // This function sets up the SYSCALL MSR for future use
    setup_syscall_msr();
    crate::serial::print("Syscall: interface initialized (INT 0x80 + SYSCALL MSR)\n");
}

/// Configure SYSCALL/SYSRET MSRs for fast system calls
fn setup_syscall_msr() {
    unsafe {
        // EFER MSR — enable SYSCALL instruction (bit 0 = SCE)
        let efer_msr: u32 = 0xC000_0080;
        let mut efer_lo: u32;
        let mut efer_hi: u32;
        core::arch::asm!(
            "rdmsr",
            in("ecx") efer_msr,
            out("eax") efer_lo,
            out("edx") efer_hi,
        );
        efer_lo |= 1; // set SCE bit
        core::arch::asm!(
            "wrmsr",
            in("ecx") efer_msr,
            in("eax") efer_lo,
            in("edx") efer_hi,
        );

        // STAR MSR — segment selectors for SYSCALL/SYSRET
        // Bits 47:32 = kernel CS (0x08), Bits 63:48 = user CS (0x18)
        let star_msr: u32 = 0xC000_0081;
        let star_val: u64 = (0x0008u64 << 32) | (0x0018u64 << 48);
        core::arch::asm!(
            "wrmsr",
            in("ecx") star_msr,
            in("eax") (star_val & 0xFFFF_FFFF) as u32,
            in("edx") (star_val >> 32) as u32,
        );

        // LSTAR MSR — syscall entry point (RIP when SYSCALL is executed)
        let lstar_msr: u32 = 0xC000_0082;
        let entry_fn   = syscall_entry as u64;
        core::arch::asm!(
            "wrmsr",
            in("ecx") lstar_msr,
            in("eax") (entry_fn & 0xFFFF_FFFF) as u32,
            in("edx") (entry_fn >> 32) as u32,
        );

        // FMASK MSR — clear IF (interrupts) on syscall entry
        let fmask_msr: u32 = 0xC000_0084;
        core::arch::asm!(
            "wrmsr",
            in("ecx") fmask_msr,
            in("eax") 0x200u32, // mask IF flag
            in("edx") 0u32,
        );
    }
}

/// SYSCALL instruction entry point (assembly trampoline)
/// Saves registers, calls syscall_handler, restores registers
#[unsafe(naked)]
unsafe extern "C" fn syscall_entry() {
    core::arch::naked_asm!(
        // On SYSCALL entry:
        //   rcx = user RIP (return address)
        //   r11 = user RFLAGS
        //   rsp = still user stack — need to swap to kernel stack
        // For now: we're all kernel mode so rsp is already correct.

        "push rcx",       // save user RIP
        "push r11",       // save user RFLAGS
        "push rbp",
        "push rbx",
        "push r12",
        "push r13",
        "push r14",
        "push r15",

        // Arguments already in rdi, rsi, rdx, r10, r8, r9
        // syscall nr in rax — move to rdi as first arg
        "mov rdi, rax",
        // rsi=arg0, rdx=arg1, rcx was clobbered by SYSCALL
        // Move r10 -> rcx for arg3 (calling convention)
        "mov rcx, r10",

        // Call the Rust handler
        "call syscall_handler",

        "pop r15",
        "pop r14",
        "pop r13",
        "pop r12",
        "pop rbx",
        "pop rbp",
        "pop r11",        // restore RFLAGS
        "pop rcx",        // restore user RIP

        "sysretq",        // return to user space (or back to kernel for now)
    );
}
