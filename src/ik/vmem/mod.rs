//! NovOS Virtual Memory Manager
//!
//! Manages per-process page tables (PML4 → PDPT → PD → PT hierarchy).
//!
//! Address space layout:
//!   0x0000_0000_0000_0000 – 0x0000_7FFF_FFFF_FFFF  User space  (128 TB)
//!   0xFFFF_8000_0000_0000 – 0xFFFF_FFFF_FFFF_FFFF  Kernel space (128 TB)
//!
//! The kernel is always identity-mapped in the upper half of every process's
//! address space, so syscalls don't need to switch page tables.
//!
//! Page sizes: 4KB (standard), 2MB (huge, used for kernel identity map)

use core::sync::atomic::{AtomicU64, Ordering};
use spin::Mutex;

// ── Constants ─────────────────────────────────────────────────────────────────

pub const PAGE_SIZE:       usize = 4096;
pub const HUGE_PAGE_SIZE:  usize = 2 * 1024 * 1024; // 2MB

/// Kernel virtual base (upper half)
pub const KERNEL_VIRT_BASE: u64 = 0xFFFF_8000_0000_0000;

/// User stack top
pub const USER_STACK_TOP:   u64 = 0x0000_7FFF_FFFF_0000;

/// User heap start
pub const USER_HEAP_START:  u64 = 0x0000_0000_1000_0000; // 256MB

/// User code load address (ELF default)
pub const USER_CODE_BASE:   u64 = 0x0000_0000_0040_0000; // 4MB

// ── Page flags ────────────────────────────────────────────────────────────────

pub const PF_PRESENT:   u64 = 1 << 0;
pub const PF_WRITABLE:  u64 = 1 << 1;
pub const PF_USER:      u64 = 1 << 2;  // accessible from Ring 3
pub const PF_HUGE:      u64 = 1 << 7;  // 2MB page
pub const PF_NX:        u64 = 1 << 63; // no-execute (for data pages)

// ── Physical frame allocator ──────────────────────────────────────────────────
//
// Very simple: a bump allocator starting at a known physical address
// above our kernel image. In a full implementation this would use
// the E820 memory map from multiboot2.

const PHYS_ALLOC_START: u64 = 0x0200_0000; // 32MB — well above kernel
static PHYS_NEXT: AtomicU64 = AtomicU64::new(PHYS_ALLOC_START);
static FREE_LIST: Mutex<u64> = Mutex::new(0);

/// Allocate one 4KB physical frame, zeroed.
pub fn alloc_frame() -> u64 {
    let mut head = FREE_LIST.lock();
    let phys = if *head != 0 {
        let p = *head;
        unsafe { *head = *(p as *const u64); }
        p
    } else {
        PHYS_NEXT.fetch_add(PAGE_SIZE as u64, Ordering::SeqCst)
    };
    drop(head); // unlock early before zeroing

    // Zero the frame
    unsafe {
        core::ptr::write_bytes(phys as *mut u8, 0, PAGE_SIZE);
    }
    phys
}

/// Free a physical frame by prepending it to the free list.
pub fn free_frame(phys: u64) {
    if phys == 0 { return; }
    let mut head = FREE_LIST.lock();
    unsafe {
        *(phys as *mut u64) = *head;
    }
    *head = phys;
}

// ── Page Table ────────────────────────────────────────────────────────────────

/// A 4-level page table hierarchy root (PML4).
/// `phys` is the physical address of the PML4 table.
pub struct PageTable {
    pub pml4_phys: u64,
}

impl PageTable {
    /// Create a new empty page table for a user process.
    /// Copies kernel mappings (upper half) from the current active CR3
    /// so that kernel code is accessible after a CR3 switch.
    pub fn new_user() -> Self {
        let pml4_phys = alloc_frame();
        let pml4 = pml4_phys as *mut u64;

        // Copy kernel half (upper 256 entries = indices 256–511)
        // from the current CR3 into the new PML4
        let current_cr3 = read_cr3();
        let current_pml4 = current_cr3 as *const u64;

        unsafe {
            for i in 256..512 {
                let src = current_pml4.add(i).read_volatile();
                pml4.add(i).write_volatile(src);
            }
        }

        PageTable { pml4_phys }
    }

    /// Map a virtual address to a physical address with given flags.
    /// Creates intermediate tables as needed.
    /// `virt` and `phys` must be page-aligned.
    pub fn map_page(&self, virt: u64, phys: u64, flags: u64) {
        let pml4_idx = ((virt >> 39) & 0x1FF) as usize;
        let pdpt_idx = ((virt >> 30) & 0x1FF) as usize;
        let pd_idx   = ((virt >> 21) & 0x1FF) as usize;
        let pt_idx   = ((virt >> 12) & 0x1FF) as usize;

        unsafe {
            let pml4 = self.pml4_phys as *mut u64;

            // PML4 → PDPT
            let pdpt_phys = ensure_table(pml4.add(pml4_idx), flags);

            // PDPT → PD
            let pdpt = pdpt_phys as *mut u64;
            let pd_phys = ensure_table(pdpt.add(pdpt_idx), flags);

            // PD → PT
            let pd = pd_phys as *mut u64;
            let pt_phys = ensure_table(pd.add(pd_idx), flags);

            // PT entry → physical page
            let pt = pt_phys as *mut u64;
            pt.add(pt_idx).write_volatile(phys | flags | PF_PRESENT);
        }
    }

    /// Map a 2MB huge page.
    pub fn map_huge_page(&self, virt: u64, phys: u64, flags: u64) {
        let pml4_idx = ((virt >> 39) & 0x1FF) as usize;
        let pdpt_idx = ((virt >> 30) & 0x1FF) as usize;
        let pd_idx   = ((virt >> 21) & 0x1FF) as usize;

        unsafe {
            let pml4 = self.pml4_phys as *mut u64;
            let pdpt_phys = ensure_table(pml4.add(pml4_idx), flags);
            let pdpt = pdpt_phys as *mut u64;
            let pd_phys = ensure_table(pdpt.add(pdpt_idx), flags);
            let pd = pd_phys as *mut u64;
            pd.add(pd_idx).write_volatile(phys | flags | PF_PRESENT | PF_HUGE);
        }
    }

    /// Map a range of pages. `virt` and `phys` must be 4KB aligned, `size` rounded up.
    pub fn map_range(&self, virt: u64, phys: u64, size: usize, flags: u64) {
        let pages = (size + PAGE_SIZE - 1) / PAGE_SIZE;
        for i in 0..pages as u64 {
            self.map_page(
                virt + i * PAGE_SIZE as u64,
                phys + i * PAGE_SIZE as u64,
                flags,
            );
        }
    }

    /// Allocate `pages` new physical frames, map them at `virt`, return phys base.
    pub fn alloc_and_map(&self, virt: u64, pages: usize, flags: u64) -> u64 {
        let phys_base = alloc_frame(); // first frame
        self.map_page(virt, phys_base, flags);
        for i in 1..pages as u64 {
            let phys = alloc_frame();
            self.map_page(virt + i * PAGE_SIZE as u64, phys, flags);
        }
        phys_base
    }

    /// Activate this page table by loading its physical address into CR3.
    pub fn activate(&self) {
        unsafe {
            core::arch::asm!(
                "mov cr3, {}",
                in(reg) self.pml4_phys,
                options(nostack)
            );
        }
    }

    /// Physical address of the PML4 (for storage in TCB).
    pub fn cr3(&self) -> u64 {
        self.pml4_phys
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

/// If the page table entry at `entry_ptr` is not present, allocate a new frame
/// and write it. Returns the physical address of the next-level table.
unsafe fn ensure_table(entry_ptr: *mut u64, flags: u64) -> u64 {
    let entry = entry_ptr.read_volatile();
    if entry & PF_PRESENT != 0 {
        entry & 0x000F_FFFF_FFFF_F000 // mask out flags, return phys addr
    } else {
        let new_phys = alloc_frame();
        entry_ptr.write_volatile(new_phys | flags | PF_PRESENT | PF_WRITABLE);
        new_phys
    }
}

fn read_cr3() -> u64 {
    let cr3: u64;
    unsafe { core::arch::asm!("mov {}, cr3", out(reg) cr3) };
    cr3
}

// ── User process address space builder ───────────────────────────────────────

/// Set up a complete user-space address space.
/// Maps:
///   - Code segment at USER_CODE_BASE (executable, user-readable)
///   - Stack at USER_STACK_TOP downward (writable, user)
/// Returns (page_table, stack_top_virtual)
pub fn create_user_address_space(
    code: &[u8],
) -> (PageTable, u64) {
    let pt = PageTable::new_user();

    // Map code pages
    let code_pages = (code.len() + PAGE_SIZE - 1) / PAGE_SIZE;
    for i in 0..code_pages {
        let phys = alloc_frame();
        let src  = &code[i * PAGE_SIZE..((i + 1) * PAGE_SIZE).min(code.len())];
        unsafe {
            core::ptr::copy_nonoverlapping(
                src.as_ptr(),
                phys as *mut u8,
                src.len(),
            );
        }
        pt.map_page(
            USER_CODE_BASE + i as u64 * PAGE_SIZE as u64,
            phys,
            PF_USER | PF_WRITABLE, // writable for now; NX can be added later
        );
    }

    // Map user stack (8 pages = 32KB)
    const STACK_PAGES: u64 = 8;
    let stack_top = USER_STACK_TOP;
    let stack_base = stack_top - STACK_PAGES * PAGE_SIZE as u64;
    for i in 0..STACK_PAGES {
        let phys = alloc_frame();
        pt.map_page(
            stack_base + i * PAGE_SIZE as u64,
            phys,
            PF_USER | PF_WRITABLE | PF_NX,
        );
    }

    (pt, stack_top - 8) // -8 for alignment
}

/// Total physical memory allocated so far (for diagnostics)
pub fn phys_allocated() -> u64 {
    PHYS_NEXT.load(Ordering::SeqCst) - PHYS_ALLOC_START
}
