//! NovOS Memory Management

pub mod bump;
pub mod freelist;
pub mod heap;

/// Heap lives at 4MB, size 8MB — plenty of room for all subsystems
pub const HEAP_START: usize = 0x0040_0000; // 4 MB
pub const HEAP_SIZE:  usize = 8 * 1024 * 1024; // 8 MB

pub fn init() {
    unsafe {
        heap::ALLOCATOR.init(HEAP_START, HEAP_SIZE);
    }
    crate::serial::print("Memory: free-list heap 8MB @ 0x400000\n");
}

/// Query heap usage (for status command / diagnostics)
pub fn heap_used()  -> usize { heap::ALLOCATOR.used() }
pub fn heap_free()  -> usize { heap::ALLOCATOR.free_bytes() }
