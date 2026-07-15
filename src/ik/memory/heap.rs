//! Global heap allocator — Free-List implementation

use super::freelist::LockedFreeList;

#[global_allocator]
pub static ALLOCATOR: LockedFreeList = LockedFreeList::new();

#[alloc_error_handler]
fn alloc_error(layout: core::alloc::Layout) -> ! {
    panic!("Heap OOM: size={} align={}", layout.size(), layout.align());
}
