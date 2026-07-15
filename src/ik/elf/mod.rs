//! NovOS ELF64 Executable Loader
//!
//! Parses ELF64 binaries and loads them into a new user-space address space.
//! Supports static executables (no dynamic linking yet).
//!
//! ELF64 file layout:
//!   ELF Header (64 bytes)
//!   Program Headers (PT_LOAD segments describe what to map)
//!   Section Headers (optional, for debugging)
//!   Data (code, rodata, data, bss)

use crate::ik::vmem::{self, PageTable, PF_USER, PF_WRITABLE, PF_NX, PAGE_SIZE};
use alloc::string::String;
use alloc::vec::Vec;

// ── ELF64 constants ───────────────────────────────────────────────────────────

const ELF_MAGIC:    [u8; 4] = [0x7F, b'E', b'L', b'F'];
const ELFCLASS64:   u8 = 2;
const ELFDATA2LSB:  u8 = 1;   // Little-endian
const ET_EXEC:      u16 = 2;  // Executable
const ET_DYN:       u16 = 3;  // Position-independent (PIE)
const EM_X86_64:    u16 = 62;
const PT_LOAD:      u32 = 1;  // Loadable segment
const PT_INTERP:    u32 = 3;  // Dynamic linker path (we don't support this yet)
const PT_PHDR:      u32 = 6;  // Program header table itself

// Segment flags
const PF_ELF_EXEC:  u32 = 1;
const PF_ELF_WRITE: u32 = 2;
const PF_ELF_READ:  u32 = 4;

// ── ELF64 Header ─────────────────────────────────────────────────────────────

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Elf64Header {
    e_ident:     [u8; 16],  // Magic, class, data encoding, version
    e_type:      u16,       // ET_EXEC or ET_DYN
    e_machine:   u16,       // EM_X86_64
    e_version:   u32,
    e_entry:     u64,       // Entry point virtual address
    e_phoff:     u64,       // Program header table offset
    e_shoff:     u64,       // Section header table offset
    e_flags:     u32,
    e_ehsize:    u16,       // Size of this header (64)
    e_phentsize: u16,       // Size of one program header entry (56)
    e_phnum:     u16,       // Number of program header entries
    e_shentsize: u16,
    e_shnum:     u16,
    e_shstrndx:  u16,
}

// ── ELF64 Program Header ──────────────────────────────────────────────────────

#[repr(C, packed)]
#[derive(Clone, Copy)]
struct Elf64ProgramHeader {
    p_type:   u32,   // PT_LOAD, PT_INTERP, etc.
    p_flags:  u32,   // PF_ELF_READ | PF_ELF_WRITE | PF_ELF_EXEC
    p_offset: u64,   // Offset in file
    p_vaddr:  u64,   // Virtual address to load at
    p_paddr:  u64,   // Physical address (usually same as vaddr for static)
    p_filesz: u64,   // Size in file
    p_memsz:  u64,   // Size in memory (may be larger — .bss zero padding)
    p_align:  u64,   // Alignment
}

// ── Load result ───────────────────────────────────────────────────────────────

pub struct LoadedElf {
    pub page_table: PageTable,  // ready-to-activate address space
    pub entry:      u64,        // virtual entry point
    pub stack_top:  u64,        // virtual top of user stack
}

// ── Loader ───────────────────────────────────────────────────────────────────

/// Parse and load an ELF64 binary from a byte slice.
/// Creates a new page table, maps all PT_LOAD segments, sets up a stack.
/// Returns `Ok(LoadedElf)` or an error string.
pub fn load(data: &[u8]) -> Result<LoadedElf, &'static str> {
    // 1. Validate ELF header
    if data.len() < 64 {
        return Err("ELF: file too small");
    }

    let hdr = unsafe { &*(data.as_ptr() as *const Elf64Header) };

    if &hdr.e_ident[0..4] != &ELF_MAGIC {
        return Err("ELF: bad magic");
    }
    if hdr.e_ident[4] != ELFCLASS64 {
        return Err("ELF: not 64-bit");
    }
    if hdr.e_ident[5] != ELFDATA2LSB {
        return Err("ELF: not little-endian");
    }
    if hdr.e_machine != EM_X86_64 {
        return Err("ELF: not x86_64");
    }
    if hdr.e_type != ET_EXEC && hdr.e_type != ET_DYN {
        return Err("ELF: not an executable");
    }
    if hdr.e_phentsize as usize != core::mem::size_of::<Elf64ProgramHeader>() {
        return Err("ELF: unexpected phentsize");
    }

    // 2. Create a new user address space
    let pt = PageTable::new_user();

    // 3. Process PT_LOAD segments
    let phoff  = hdr.e_phoff as usize;
    let phnum  = hdr.e_phnum as usize;

    for i in 0..phnum {
        let ph_offset = phoff + i * core::mem::size_of::<Elf64ProgramHeader>();
        if ph_offset + core::mem::size_of::<Elf64ProgramHeader>() > data.len() {
            return Err("ELF: program header out of bounds");
        }

        let ph = unsafe {
            &*(data.as_ptr().add(ph_offset) as *const Elf64ProgramHeader)
        };

        if ph.p_type != PT_LOAD {
            continue;
        }

        if ph.p_filesz == 0 && ph.p_memsz == 0 {
            continue;
        }

        // Determine page-aligned bounds
        let virt_start  = ph.p_vaddr & !(PAGE_SIZE as u64 - 1);
        let virt_end    = (ph.p_vaddr + ph.p_memsz + PAGE_SIZE as u64 - 1)
                            & !(PAGE_SIZE as u64 - 1);
        let num_pages   = ((virt_end - virt_start) / PAGE_SIZE as u64) as usize;

        // Determine page flags
        let mut page_flags = PF_USER;
        if ph.p_flags & PF_ELF_WRITE != 0 {
            page_flags |= PF_WRITABLE;
        }
        if ph.p_flags & PF_ELF_EXEC == 0 {
            page_flags |= PF_NX;
        }

        // Allocate and map pages, copy file content
        for page_i in 0..num_pages {
            let phys = vmem::alloc_frame();
            let virt = virt_start + page_i as u64 * PAGE_SIZE as u64;

            // Calculate what file bytes go into this page
            let page_virt_start = virt;
            let page_virt_end   = virt + PAGE_SIZE as u64;

            let seg_file_start = ph.p_vaddr;
            let seg_file_end   = ph.p_vaddr + ph.p_filesz;

            // Copy file data that falls within this page
            let copy_start = seg_file_start.max(page_virt_start);
            let copy_end   = seg_file_end.min(page_virt_end);

            if copy_start < copy_end {
                let file_offset = (ph.p_offset + (copy_start - seg_file_start)) as usize;
                let copy_len    = (copy_end - copy_start) as usize;
                let dst_offset  = (copy_start - page_virt_start) as usize;

                if file_offset + copy_len <= data.len() {
                    unsafe {
                        core::ptr::copy_nonoverlapping(
                            data.as_ptr().add(file_offset),
                            (phys as *mut u8).add(dst_offset),
                            copy_len,
                        );
                    }
                }
                // BSS region (memsz > filesz) is already zeroed by alloc_frame()
            }

            pt.map_page(virt, phys, page_flags);
        }
    }

    // 4. Set up user stack (8 pages = 32KB)
    const STACK_PAGES: u64 = 8;
    let stack_top  = vmem::USER_STACK_TOP;
    let stack_base = stack_top - STACK_PAGES * PAGE_SIZE as u64;

    for i in 0..STACK_PAGES {
        let phys = vmem::alloc_frame();
        pt.map_page(
            stack_base + i * PAGE_SIZE as u64,
            phys,
            PF_USER | PF_WRITABLE | PF_NX,
        );
    }

    let entry = hdr.e_entry;
    crate::serial::print("ELF: loaded entry=0x");
    crate::serial::print_hex(entry);
    crate::serial::print("\n");

    Ok(LoadedElf {
        page_table: pt,
        entry,
        stack_top: stack_top - 8, // 8-byte aligned
    })
}

/// Load an ELF binary from the VFS filesystem.
/// Path example: "/bin/shell"
pub fn load_from_vfs(path: &str) -> Result<LoadedElf, &'static str> {
    let data = crate::fs::read_file(path).map_err(|_| "ELF: file not found in VFS")?;
    load(&data)
}

/// Spawn a new user-space process from an ELF binary in the VFS.
/// Returns the new process PID.
pub fn spawn_from_vfs(path: &str, name: &str) -> Result<u64, &'static str> {
    let loaded = load_from_vfs(path)?;

    let pid = {
        let mut table = crate::ik::process::PROCESS_TABLE.lock();
        let pid = table.alloc_pid();

        let proc = crate::ik::process::Process::new_user(
            pid,
            table.current,
            name,
            loaded.entry,
            loaded.stack_top,
            32 * 1024, // 32KB stack
            loaded.page_table.cr3(),
            crate::ik::process::Capabilities::none(), // user starts with no caps
        );

        table.add(proc);
        pid
    };

    // Store the page table somewhere it won't be dropped
    // (In a full impl, it lives inside the Process struct;
    //  for now we leak it — page tables are long-lived anyway)
    core::mem::forget(loaded.page_table);

    crate::serial::print("ELF: spawned PID=");
    crate::serial::print(&alloc::format!("{} name={}\n", pid, name));

    Ok(pid)
}
