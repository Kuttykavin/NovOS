//! System timer — PIT IRQ0 tick counter for frame timing and scheduling hooks

use core::sync::atomic::{AtomicU64, Ordering};

pub static TICKS: AtomicU64 = AtomicU64::new(0);

pub fn ticks() -> u64 {
    TICKS.load(Ordering::Relaxed)
}

pub fn tick() {
    TICKS.fetch_add(1, Ordering::Relaxed);
}

/// Returns true every `interval` ticks (~10ms per tick at 100Hz).
pub fn every(interval: u64) -> bool {
    let t = ticks();
    interval > 0 && t % interval == 0
}
