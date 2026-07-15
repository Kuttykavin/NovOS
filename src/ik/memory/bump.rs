//! Bump Allocator
//!
//! The simplest possible heap allocator.
//! Allocations move a pointer forward.
//! We'll replace this with a proper free-list allocator later.

use core::alloc::Layout;
use spin::Mutex;

pub struct BumpAllocator {
    heap_start:  usize,
    heap_end:    usize,
    next:        usize,
    allocations: usize,
}

impl BumpAllocator {
    pub const fn new() -> Self {
        BumpAllocator {
            heap_start:  0,
            heap_end:    0,
            next:        0,
            allocations: 0,
        }
    }

    pub unsafe fn init(&mut self, start: usize, size: usize) {
        self.heap_start  = start;
        self.heap_end    = start + size;
        self.next        = start;
        self.allocations = 0;
    }

    pub fn used(&self) -> usize {
        self.next - self.heap_start
    }

    pub fn remaining(&self) -> usize {
        self.heap_end - self.next
    }

    fn alloc_inner(&mut self, layout: Layout) -> *mut u8 {
        let alloc_start = align_up(self.next, layout.align());
        let alloc_end   = alloc_start + layout.size();

        if alloc_end > self.heap_end {
            core::ptr::null_mut()
        } else {
            self.next         = alloc_end;
            self.allocations += 1;
            alloc_start as *mut u8
        }
    }

    fn dealloc_inner(&mut self) {
        self.allocations -= 1;
        if self.allocations == 0 {
            self.next = self.heap_start;
        }
    }
}

/// Our own wrapper so we can implement GlobalAlloc (orphan rule)
pub struct LockedBumpAllocator(pub Mutex<BumpAllocator>);

impl LockedBumpAllocator {
    pub const fn new() -> Self {
        LockedBumpAllocator(Mutex::new(BumpAllocator::new()))
    }

    pub fn used(&self) -> usize {
        self.0.lock().used()
    }

    pub fn remaining(&self) -> usize {
        self.0.lock().remaining()
    }

    pub unsafe fn init(&self, start: usize, size: usize) {
        self.0.lock().init(start, size);
    }
}

unsafe impl core::alloc::GlobalAlloc for LockedBumpAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0.lock().alloc_inner(layout)
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {
        self.0.lock().dealloc_inner();
    }
}

fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}
