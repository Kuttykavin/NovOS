//! NovOS Preemptive Scheduler
//!
//! Called from the timer IRQ (IRQ0) every tick (~10ms at 100Hz).
//! Implements round-robin scheduling with priority weighting.
//!
//! Context switch strategy:
//!   For now we use cooperative switching between kernel tasks.
//!   Full preemptive switching (saving/restoring all registers via
//!   the interrupt frame) will be wired in once the TSS is set up.
//!
//! The scheduler is intentionally minimal — correctness over cleverness.

use crate::ik::process::{PROCESS_TABLE, ProcessState};
use spin::Mutex;

/// How many timer ticks each process gets before being preempted
const TIME_SLICE: u64 = 5; // ~50ms at 100Hz

/// Scheduler state
pub struct Scheduler {
    pub tick:       u64, // total scheduler ticks
    pub enabled:    bool,
    pub slice_used: u64, // ticks used by current process this slice
}

impl Scheduler {
    pub const fn new() -> Self {
        Scheduler {
            tick:       0,
            enabled:    false,
            slice_used: 0,
        }
    }
}

pub static SCHED: Mutex<Scheduler> = Mutex::new(Scheduler::new());

/// Enable scheduling (called after all kernel init is done)
pub fn enable() {
    SCHED.lock().enabled = true;
    crate::serial::print("Scheduler: preemptive round-robin enabled\n");
}

/// Called by the timer IRQ every tick.
/// Returns true if a context switch should happen.
pub fn tick() -> bool {
    let mut sched = SCHED.lock();
    sched.tick       += 1;
    sched.slice_used += 1;

    if !sched.enabled {
        return false;
    }

    let tick = sched.tick;
    let should_switch = sched.slice_used >= TIME_SLICE;

    if should_switch {
        sched.slice_used = 0;
    }
    drop(sched);

    // Wake any sleeping processes
    {
        let mut table = PROCESS_TABLE.lock();
        table.wake_sleepers(tick);
    }

    should_switch
}

/// Perform a round-robin task switch (called when tick() returns true).
/// For kernel tasks this is cooperative — we just update the "current" pointer.
/// Real register save/restore happens in the interrupt handler (interrupts/mod.rs).
pub fn schedule() {
    let mut table = PROCESS_TABLE.lock();

    // Count the tick for the current process
    let cur_pid = table.current;
    if let Some(cur) = table.get_mut(cur_pid) {
        cur.ticks_used += 1;
        // If still running (not blocked/sleeping), mark it ready so others can run
        if cur.state == ProcessState::Running {
            cur.state = ProcessState::Ready;
        }
    }

    // Pick next ready task
    let next_pid = table.next_ready();

    // Mark next task as running
    if let Some(next) = table.get_mut(next_pid) {
        next.state = ProcessState::Running;
    }

    table.current = next_pid;
}

/// Get current scheduler tick count
pub fn ticks() -> u64 {
    SCHED.lock().tick
}

/// Yield the current time slice voluntarily
pub fn yield_now() {
    {
        let mut sched = SCHED.lock();
        let rem = sched.tick % 5;
        sched.tick += 4 - rem;
    }
    unsafe { core::arch::asm!("int 0x20"); }
}

/// Put current process to sleep for approximately `ms` milliseconds
pub fn sleep(ms: u64) {
    crate::ik::process::sleep_ms(ms);
    yield_now();
}

/// Statistics for display
pub fn stats() -> alloc::string::String {
    use alloc::format;
    let s = SCHED.lock();
    format!("Scheduler: ticks={} enabled={}", s.tick, s.enabled)
}
