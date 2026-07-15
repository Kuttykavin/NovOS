/* NovOS Boot — Multiboot2 with framebuffer request */

.set MB2_MAGIC,    0xe85250d6
.set MB2_ARCH,     0
.set MB2_LEN,      (mb2_end - mb2_start)
.set MB2_CHECK,    (0 - MB2_MAGIC - MB2_ARCH - MB2_LEN)
.set STACK_SIZE,   0x4000

.section .multiboot2, "a"
.align 8
mb2_start:
    .long MB2_MAGIC
    .long MB2_ARCH
    .long MB2_LEN
    .long MB2_CHECK

    /* ── Framebuffer tag: request 800x600x32 ── */
    .align 8
    .short 5        /* type = framebuffer */
    .short 0        /* flags */
    .long  20       /* size */
    .long  800      /* width */
    .long  600      /* height */
    .long  32       /* depth (bits per pixel) */

    /* ── End tag ── */
    .align 8
    .short 0
    .short 0
    .long  8
mb2_end:

/* ── 32-bit entry ── */
.section .text
.code32
.global _start
_start:
    cli
    cld

    /* Save multiboot2 magic and info pointer to memory IMMEDIATELY
       before anything clobbers eax/ebx */
    mov  dword ptr [saved_magic], eax
    mov  dword ptr [saved_info],  ebx

    mov  esp, 0x7FFFF

    /* ── Enable PAE ── */
    mov  eax, cr4
    or   eax, (1 << 5)
    mov  cr4, eax

    /* ── Page tables at 0x1000, 0x2000, 0x3000 ── */
    mov  edi, 0x1000
    xor  eax, eax
    mov  ecx, 0x3000 / 4
    rep  stosd

    mov  dword ptr [0x1000], (0x2000 | 3)
    mov  dword ptr [0x2000], (0x3000 | 3)

    /* Map first 4GB using 4 PDPT entries pointing to 4 PDs */
    /* PDPT[0] -> PD at 0x3000 (covers 0GB-1GB) */
    mov  dword ptr [0x2000], (0x3000 | 3)
    /* PDPT[1] -> PD at 0x4000 (covers 1GB-2GB) */
    mov  dword ptr [0x2008], (0x4000 | 3)
    /* PDPT[2] -> PD at 0x5000 (covers 2GB-3GB) */
    mov  dword ptr [0x2010], (0x5000 | 3)
    /* PDPT[3] -> PD at 0x6000 (covers 3GB-4GB, includes 0xFb000000) */
    mov  dword ptr [0x2018], (0x6000 | 3)

    /* Zero all 4 PDs */
    mov  edi, 0x3000
    xor  eax, eax
    mov  ecx, (4 * 4096) / 4
    rep  stosd

    /* Fill PD0: 0x00000000 - 0x3FFFFFFF (512 x 2MB) */
    mov  edi, 0x3000
    mov  eax, 0x83
    mov  ecx, 512
.fill0:
    mov  dword ptr [edi], eax
    mov  dword ptr [edi+4], 0
    add  eax, 0x200000
    add  edi, 8
    loop .fill0

    /* Fill PD1: 0x40000000 - 0x7FFFFFFF */
    mov  edi, 0x4000
    mov  eax, (0x40000000 | 0x83)
    mov  ecx, 512
.fill1:
    mov  dword ptr [edi], eax
    mov  dword ptr [edi+4], 0
    add  eax, 0x200000
    add  edi, 8
    loop .fill1

    /* Fill PD2: 0x80000000 - 0xBFFFFFFF */
    mov  edi, 0x5000
    mov  eax, (0x80000000 | 0x83)
    mov  ecx, 512
.fill2:
    mov  dword ptr [edi], eax
    mov  dword ptr [edi+4], 0
    add  eax, 0x200000
    add  edi, 8
    loop .fill2

    /* Fill PD3: 0xC0000000 - 0xFFFFFFFF (covers 0xFb000000) */
    mov  edi, 0x6000
    mov  eax, (0xC0000000 | 0x83)
    mov  ecx, 512
.fill3:
    mov  dword ptr [edi], eax
    mov  dword ptr [edi+4], 0
    add  eax, 0x200000
    add  edi, 8
    loop .fill3

    mov  eax, 0x1000
    mov  cr3, eax

    mov  ecx, 0xC0000080
    rdmsr
    or   eax, (1 << 8)
    wrmsr

    mov  eax, cr0
    or   eax, (1 << 31)
    mov  cr0, eax

    lgdt [gdt64_ptr]
    ljmp 0x08, OFFSET _start64

.align 16
gdt64:
    .quad 0
    .quad 0x00AF9A000000FFFF
    .quad 0x00CF92000000FFFF
gdt64_end:
gdt64_ptr:
    .short (gdt64_end - gdt64 - 1)
    .long  gdt64

.code64
_start64:
    xor  ax, ax
    mov  ss, ax
    mov  ds, ax
    mov  es, ax
    mov  fs, ax
    mov  gs, ax

    lea  rsp, [rip + stack_top]

    /* Save r12/r13 before BSS zero clobbers rdi/rcx */
    lea  rax, [rip + saved_magic]
    mov  edi, dword ptr [rax]       /* zero-extend magic into rdi */
    lea  rax, [rip + saved_info]
    mov  esi, dword ptr [rax]       /* zero-extend info ptr into rsi */
    mov  r12, rdi
    mov  r13, rsi

    /* Zero BSS */
    lea  rdi, [rip + _bss_start]
    lea  rcx, [rip + _bss_end]
    sub  rcx, rdi
    xor  eax, eax
    rep  stosb

    /* Restore args into rdi, rsi */
    mov  rdi, r12
    mov  rsi, r13

    call kernel_main

.hang:
    hlt
    jmp  .hang

.section .bss
.align 16
.global _bss_start
_bss_start:
stack_bottom:
    .skip STACK_SIZE
stack_top:
.global _bss_end
_bss_end:

/* Storage for multiboot2 args — in .data so not zeroed by BSS init */
.section .data
.align 4
saved_magic: .long 0
saved_info:  .long 0
