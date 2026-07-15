//! Free-List Allocator for NovOS
//!
//! A proper heap allocator that can actually free memory.
//! Uses a sorted linked list of free blocks embedded directly
//! in the free memory itself — no external metadata needed.
//!
//! Layout of each free block (stored in the heap itself):
//!   [size: usize | next: *mut FreeBlock | ... free space ...]

use core::alloc::Layout;
use core::ptr::NonNull;
use spin::Mutex;

/// A node in the free list, stored inside the free memory itself.
struct FreeBlock {
    size: usize,           // total size of this free block (including header)
    next: Option<NonNull<FreeBlock>>,
}

impl FreeBlock {
    const SIZE: usize = core::mem::size_of::<FreeBlock>();
}

pub struct FreeListAllocator {
    head: Option<NonNull<FreeBlock>>,
    heap_start: usize,
    heap_end:   usize,
}

// SAFETY: We are the kernel. Single-threaded behind a Mutex.
unsafe impl Send for FreeListAllocator {}

impl FreeListAllocator {
    pub const fn new() -> Self {
        FreeListAllocator {
            head:       None,
            heap_start: 0,
            heap_end:   0,
        }
    }

    /// Initialize with a contiguous memory region.
    pub unsafe fn init(&mut self, start: usize, size: usize) {
        self.heap_start = start;
        self.heap_end   = start + size;

        // The entire heap starts as one giant free block
        let block = start as *mut FreeBlock;
        block.write(FreeBlock {
            size: size,
            next: None,
        });
        self.head = NonNull::new(block);
    }

    pub fn used(&self) -> usize {
        let mut free = 0usize;
        let mut cur = self.head;
        while let Some(b) = cur {
            let block = unsafe { b.as_ref() };
            free += block.size;
            cur = block.next;
        }
        (self.heap_end - self.heap_start).saturating_sub(free)
    }

    pub fn free_bytes(&self) -> usize {
        let mut free = 0usize;
        let mut cur = self.head;
        while let Some(b) = cur {
            let block = unsafe { b.as_ref() };
            free += block.size;
            cur = block.next;
        }
        free
    }

    unsafe fn alloc_inner(&mut self, layout: Layout) -> *mut u8 {
        // Minimum allocation: must fit a FreeBlock header when freed
        let size = layout.size().max(FreeBlock::SIZE);
        let align = layout.align().max(core::mem::align_of::<FreeBlock>());

        let mut prev: Option<NonNull<FreeBlock>> = None;
        let mut cur  = self.head;

        while let Some(mut block_ptr) = cur {
            let block = block_ptr.as_ref();
            let block_addr = block_ptr.as_ptr() as usize;

            // Calculate aligned start for the allocation within this block
            let alloc_start = align_up(block_addr + FreeBlock::SIZE, align);
            let alloc_end   = alloc_start + size;
            let block_end   = block_addr + block.size;

            if alloc_end <= block_end {
                // This block is large enough — carve out the allocation

                let remaining = block_end - alloc_end;

                // Can we split? Only if the remainder fits a FreeBlock header
                if remaining >= FreeBlock::SIZE {
                    // Split: create a new free block after our allocation
                    let new_block = alloc_end as *mut FreeBlock;
                    new_block.write(FreeBlock {
                        size: remaining,
                        next: block.next,
                    });

                    // Link new block in place of current
                    let new_ptr = NonNull::new_unchecked(new_block);
                    if let Some(mut p) = prev {
                        p.as_mut().next = Some(new_ptr);
                    } else {
                        self.head = Some(new_ptr);
                    }
                } else {
                    // Use the whole block — just unlink it
                    if let Some(mut p) = prev {
                        p.as_mut().next = block.next;
                    } else {
                        self.head = block.next;
                    }
                }

                return alloc_start as *mut u8;
            }

            prev = cur;
            cur  = block.next;
        }

        // No block large enough
        core::ptr::null_mut()
    }

    unsafe fn dealloc_inner(&mut self, ptr: *mut u8, layout: Layout) {
        let size = layout.size().max(FreeBlock::SIZE);
        let addr = ptr as usize;

        // Write a new FreeBlock header at the freed address
        let freed = ptr as *mut FreeBlock;
        freed.write(FreeBlock {
            size: size + (addr - align_down(addr, core::mem::align_of::<FreeBlock>())),
            next: None,
        });

        // Insert in sorted order (by address) so we can coalesce
        let freed_ptr = NonNull::new_unchecked(freed);
        let freed_addr = freed as usize;

        let mut prev: Option<NonNull<FreeBlock>> = None;
        let mut cur = self.head;

        while let Some(b) = cur {
            if (b.as_ptr() as usize) > freed_addr {
                break;
            }
            prev = cur;
            cur  = b.as_ref().next;
        }

        // Insert freed block between prev and cur
        (*freed).next = cur;

        if let Some(mut p) = prev {
            p.as_mut().next = Some(freed_ptr);
        } else {
            self.head = Some(freed_ptr);
        }

        // Coalesce with next block if adjacent
        self.coalesce(freed_ptr);

        // Coalesce prev with freed block if adjacent
        if let Some(p) = prev {
            self.coalesce(p);
        }
    }

    /// Merge block with its successor if they are physically adjacent
    unsafe fn coalesce(&mut self, mut block_ptr: NonNull<FreeBlock>) {
        let block = block_ptr.as_mut();
        if let Some(next_ptr) = block.next {
            let block_end = block_ptr.as_ptr() as usize + block.size;
            let next_addr = next_ptr.as_ptr() as usize;
            if block_end == next_addr {
                // Adjacent — merge
                block.size += next_ptr.as_ref().size;
                block.next  = next_ptr.as_ref().next;
            }
        }
    }
}

/// Locked wrapper for use as a global allocator
pub struct LockedFreeList(pub Mutex<FreeListAllocator>);

impl LockedFreeList {
    pub const fn new() -> Self {
        LockedFreeList(Mutex::new(FreeListAllocator::new()))
    }

    pub unsafe fn init(&self, start: usize, size: usize) {
        self.0.lock().init(start, size);
    }

    pub fn used(&self)       -> usize { self.0.lock().used() }
    pub fn free_bytes(&self) -> usize { self.0.lock().free_bytes() }
}

unsafe impl core::alloc::GlobalAlloc for LockedFreeList {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        self.0.lock().alloc_inner(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        self.0.lock().dealloc_inner(ptr, layout);
    }
}

// ── Helpers ──

#[inline]
fn align_up(addr: usize, align: usize) -> usize {
    (addr + align - 1) & !(align - 1)
}

#[inline]
fn align_down(addr: usize, align: usize) -> usize {
    addr & !(align - 1)
}
