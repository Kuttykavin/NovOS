//! NovOS Process Manager
//!
//! Implements Task Control Blocks (TCBs), the task list,
//! and cooperative/preemptive task management.
//!
//! Architecture:
//!   PID 0 — idle task (kernel hlt loop)
//!   PID 1 — init (kernel main loop, current monolithic kernel)
//!   PID 2+ — future user-space processes

use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;

// ── Process States ──────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProcessState {
    Running,   // currently on CPU
    Ready,     // in run queue, waiting for CPU
    Blocked,   // waiting for I/O or event
    Sleeping,  // waiting for timer wake
    Dead,      // exited, waiting to be reaped
}

// ── Privilege Level ─────────────────────────────────────────────────────────

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ring {
    Kernel = 0,
    User   = 3,
}

// ── Saved CPU Registers (x86_64) ────────────────────────────────────────────
//
// These are saved/restored during a context switch.
// Layout matches what the timer ISR will push onto the stack.

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct CpuRegisters {
    // General purpose
    pub rax: u64,
    pub rbx: u64,
    pub rcx: u64,
    pub rdx: u64,
    pub rsi: u64,
    pub rdi: u64,
    pub rbp: u64,
    pub r8:  u64,
    pub r9:  u64,
    pub r10: u64,
    pub r11: u64,
    pub r12: u64,
    pub r13: u64,
    pub r14: u64,
    pub r15: u64,
    // Special
    pub rip:    u64, // instruction pointer
    pub rsp:    u64, // stack pointer
    pub rflags: u64, // CPU flags
    pub cs:     u64, // code segment
    pub ss:     u64, // stack segment
}

// ── File Descriptor ──────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct FileDescriptor {
    pub fd:    u32,
    pub path:  String,
    pub pos:   usize,
    pub flags: u32, // O_READ=1, O_WRITE=2
}

// ── Capability Flags ─────────────────────────────────────────────────────────
// What this process is allowed to do. Every new process starts with nothing.
// The user (or parent process) grants capabilities explicitly.

#[derive(Clone, Copy, Debug, Default)]
pub struct Capabilities {
    pub can_network:  bool,
    pub can_obd:      bool,
    pub can_audio:    bool,
    pub can_fs_read:  bool,
    pub can_fs_write: bool,
    pub can_spawn:    bool,
    pub can_kill:     bool,
    pub is_kernel:    bool, // kernel processes bypass all checks
}

impl Capabilities {
    /// Full kernel privileges
    pub fn kernel() -> Self {
        Capabilities {
            can_network:  true,
            can_obd:      true,
            can_audio:    true,
            can_fs_read:  true,
            can_fs_write: true,
            can_spawn:    true,
            can_kill:     true,
            is_kernel:    true,
        }
    }

    /// Minimal user-space process (nothing allowed by default)
    pub fn none() -> Self {
        Capabilities::default()
    }
}

// ── Task Control Block ────────────────────────────────────────────────────────

pub struct Process {
    pub pid:       u64,
    pub parent:    u64,             // parent PID
    pub name:      String,
    pub state:     ProcessState,
    pub ring:      Ring,

    pub regs:      CpuRegisters,    // saved CPU state for context switch
    pub cr3:       u64,             // page table root (physical addr)

    pub stack_top: u64,             // virtual top of stack
    pub stack_size: usize,

    pub heap_start: u64,
    pub heap_size:  usize,

    pub open_files: Vec<FileDescriptor>,
    pub caps:       Capabilities,

    pub priority:   u8,             // 0=lowest, 255=highest
    pub ticks_used: u64,            // total CPU ticks consumed
    pub sleep_until: u64,           // wake tick (only valid in Sleeping state)

    pub exit_code:  i32,
}

impl Process {
    /// Create the idle kernel process (PID 0)
    pub fn idle() -> Self {
        Process {
            pid:        0,
            parent:     0,
            name:       String::from("idle"),
            state:      ProcessState::Ready,
            ring:       Ring::Kernel,
            regs:       CpuRegisters::default(),
            cr3:        0,
            stack_top:  0,
            stack_size: 0,
            heap_start: 0,
            heap_size:  0,
            open_files: Vec::new(),
            caps:       Capabilities::kernel(),
            priority:   0,
            ticks_used: 0,
            sleep_until: 0,
            exit_code:  0,
        }
    }

    /// Create the init kernel process (PID 1 — current monolithic kernel)
    pub fn init() -> Self {
        Process {
            pid:        1,
            parent:     0,
            name:       String::from("init"),
            state:      ProcessState::Running,
            ring:       Ring::Kernel,
            regs:       CpuRegisters::default(),
            cr3:        0, // uses current kernel cr3
            stack_top:  0,
            stack_size: 0,
            heap_start: 0,
            heap_size:  0,
            open_files: Vec::new(),
            caps:       Capabilities::kernel(),
            priority:   128,
            ticks_used: 0,
            sleep_until: 0,
            exit_code:  0,
        }
    }

    /// Create a new user-space process entry
    /// (stack/heap must be allocated and filled before spawning)
    pub fn new_user(
        pid: u64,
        parent: u64,
        name: &str,
        entry: u64,
        stack_top: u64,
        stack_size: usize,
        cr3: u64,
        caps: Capabilities,
    ) -> Self {
        let mut regs = CpuRegisters::default();
        regs.rip    = entry;
        regs.rsp    = stack_top;
        regs.rflags = 0x200; // interrupts enabled
        regs.cs     = 0x1B;  // user code segment (Ring 3)
        regs.ss     = 0x23;  // user stack segment (Ring 3)

        Process {
            pid,
            parent,
            name: String::from(name),
            state: ProcessState::Ready,
            ring:  Ring::User,
            regs,
            cr3,
            stack_top,
            stack_size,
            heap_start: 0,
            heap_size:  0,
            open_files: Vec::new(),
            caps,
            priority:   100,
            ticks_used: 0,
            sleep_until: 0,
            exit_code:  0,
        }
    }
}

// ── Process Table ─────────────────────────────────────────────────────────────

pub struct ProcessTable {
    pub processes:  Vec<Process>,
    pub current:    u64,   // PID of currently running process
    next_pid:       u64,
}

impl ProcessTable {
    pub const fn new() -> Self {
        ProcessTable {
            processes: Vec::new(),
            current:   1,
            next_pid:  2,
        }
    }

    /// Allocate and return the next PID
    pub fn alloc_pid(&mut self) -> u64 {
        let pid = self.next_pid;
        self.next_pid += 1;
        pid
    }

    /// Add a process to the table
    pub fn add(&mut self, p: Process) {
        self.processes.push(p);
    }

    /// Get immutable reference to a process by PID
    pub fn get(&self, pid: u64) -> Option<&Process> {
        self.processes.iter().find(|p| p.pid == pid)
    }

    /// Get mutable reference to a process by PID
    pub fn get_mut(&mut self, pid: u64) -> Option<&mut Process> {
        self.processes.iter_mut().find(|p| p.pid == pid)
    }

    /// Get mutable reference to the current running process
    pub fn current_mut(&mut self) -> Option<&mut Process> {
        let pid = self.current;
        self.get_mut(pid)
    }

    /// Mark a process as dead, store exit code
    pub fn kill(&mut self, pid: u64, code: i32) {
        if let Some(p) = self.get_mut(pid) {
            p.state     = ProcessState::Dead;
            p.exit_code = code;
        }
    }

    /// Remove dead processes from the table (reap zombies)
    pub fn reap(&mut self) {
        self.processes.retain(|p| p.state != ProcessState::Dead);
    }

    /// Round-robin: pick the next Ready process after current
    /// Returns PID of next to run, or 0 (idle) if none ready
    pub fn next_ready(&self) -> u64 {
        let count = self.processes.len();
        if count == 0 { return 0; }

        // Find index of current
        let cur_idx = self.processes.iter()
            .position(|p| p.pid == self.current)
            .unwrap_or(0);

        // Search from cur_idx+1 wrapping around
        for i in 1..=count {
            let idx = (cur_idx + i) % count;
            let p = &self.processes[idx];
            if p.state == ProcessState::Ready && p.pid != 0 {
                return p.pid;
            }
        }

        // Only idle is available
        0
    }

    /// Wake any sleeping processes whose sleep_until <= current_tick
    pub fn wake_sleepers(&mut self, current_tick: u64) {
        for p in self.processes.iter_mut() {
            if p.state == ProcessState::Sleeping && p.sleep_until <= current_tick {
                p.state = ProcessState::Ready;
            }
        }
    }

    /// Proxy for process count (used by Settings app)
    pub fn window_count_proxy(&self) -> usize {
        self.processes.len()
    }

    /// Summary for status display
    pub fn summary(&self) -> alloc::vec::Vec<alloc::string::String> {        use alloc::format;
        let mut lines = alloc::vec::Vec::new();
        lines.push(format!("PID  PRI  STATE      RING    NAME"));
        lines.push(format!("---  ---  ---------  ------  ----"));
        for p in &self.processes {
            let state = match p.state {
                ProcessState::Running  => "RUNNING  ",
                ProcessState::Ready    => "READY    ",
                ProcessState::Blocked  => "BLOCKED  ",
                ProcessState::Sleeping => "SLEEPING ",
                ProcessState::Dead     => "DEAD     ",
            };
            let ring = match p.ring {
                Ring::Kernel => "KERNEL",
                Ring::User   => "USER  ",
            };
            lines.push(format!("{:<4} {:<4} {}  {}  {}",
                p.pid, p.priority, state, ring, p.name));
        }
        lines
    }
}

// ── Global Process Table ──────────────────────────────────────────────────────

pub static PROCESS_TABLE: Mutex<ProcessTable> = Mutex::new(ProcessTable::new());

// ── Public API ────────────────────────────────────────────────────────────────

/// Initialize the process manager — creates idle (PID 0) and init (PID 1)
pub fn init() {
    {
        let mut table = PROCESS_TABLE.lock();
        table.add(Process::idle());
        table.add(Process::init());
    }
    crate::serial::print("Process: manager initialized (PID 0=idle, PID 1=init)\n");
}

/// Spawn a new kernel task (runs in ring 0, no address space switch)
/// Returns the new PID
pub fn spawn_kernel(name: &str, entry: fn() -> !) -> u64 {
    let mut table = PROCESS_TABLE.lock();
    let pid = table.alloc_pid();

    // Allocate a kernel stack (16KB)
    const STACK_SIZE: usize = 16 * 1024;
    let stack = alloc_kernel_stack(STACK_SIZE);

    let stack_top = stack + STACK_SIZE as u64;

    // Manufacture the initial interrupt frame so `iretq` works
    // 5 words for CPU (SS, RSP, RFLAGS, CS, RIP)
    // 15 words for GP registers (rax..r15)
    let frame_ptr = stack_top - (20 * 8);
    
    unsafe {
        let frame = frame_ptr as *mut u64;
        
        // --- CPU Frame ---
        core::ptr::write(frame.add(19), 0x10);        // SS
        core::ptr::write(frame.add(18), stack_top);   // RSP
        core::ptr::write(frame.add(17), 0x200);       // RFLAGS (IF=1)
        core::ptr::write(frame.add(16), 0x08);        // CS
        core::ptr::write(frame.add(15), entry as u64);// RIP
        
        // --- General Purpose Registers ---
        // 14..0 are r15..rax. We initialize them to 0.
        for i in 0..15 {
            core::ptr::write(frame.add(i), 0);
        }
    }

    let mut regs = CpuRegisters::default();
    regs.rip    = entry as u64;
    regs.rsp    = frame_ptr; // Point to the bottom of the manufactured frame
    regs.rflags = 0x200;
    regs.cs     = 0x08; // kernel code segment
    regs.ss     = 0x10; // kernel data segment

    let p = Process {
        pid,
        parent: 1,
        name:   alloc::string::String::from(name),
        state:  ProcessState::Ready,
        ring:   Ring::Kernel,
        regs,
        cr3:    read_cr3(),
        stack_top:  stack + STACK_SIZE as u64,
        stack_size: STACK_SIZE,
        heap_start: 0,
        heap_size:  0,
        open_files: alloc::vec::Vec::new(),
        caps:   Capabilities::kernel(),
        priority: 100,
        ticks_used: 0,
        sleep_until: 0,
        exit_code: 0,
    };

    table.add(p);
    crate::serial::print("Process: spawned kernel task PID=");
    crate::serial::print(&alloc::format!("{} name={}\n", pid, name));
    pid
}

/// Put current process to sleep for `ms` milliseconds
/// (approximate — based on timer ticks at ~100Hz)
pub fn sleep_ms(ms: u64) {
    let wake_tick = crate::timer::ticks() + ms / 10;
    let mut table = PROCESS_TABLE.lock();
    let pid = table.current;
    if let Some(p) = table.get_mut(pid) {
        p.state       = ProcessState::Sleeping;
        p.sleep_until = wake_tick;
    }
}

/// Kill a process by PID
pub fn kill(pid: u64) {
    PROCESS_TABLE.lock().kill(pid, -1);
    crate::serial::print(&alloc::format!("Process: killed PID {}\n", pid));
}

/// Get PID of currently running process
pub fn current_pid() -> u64 {
    PROCESS_TABLE.lock().current
}

/// Return process list as display strings (for `ps` shell command)
pub fn list() -> alloc::vec::Vec<alloc::string::String> {
    PROCESS_TABLE.lock().summary()
}

// ── Internal helpers ──────────────────────────────────────────────────────────

fn alloc_kernel_stack(size: usize) -> u64 {
    // Allocate via global allocator, leak intentionally (kernel stacks live forever)
    let layout = core::alloc::Layout::from_size_align(size, 16).unwrap();
    unsafe {
        let ptr = alloc::alloc::alloc(layout);
        if ptr.is_null() {
            panic!("Failed to allocate kernel stack");
        }
        ptr as u64
    }
}

fn read_cr3() -> u64 {
    let cr3: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) cr3) };
    cr3
}
