# NovOS Subsystem Maturity Model
**Version:** 1.0 | **Date:** 2026-07-01

---

## Maturity Levels

| Level | Name | Meaning |
|-------|------|---------|
| L0 | Idea | Concept only. No code. |
| L1 | Prototype | Proof of concept. Not production ready. |
| L2 | Implemented | Code exists. May have known gaps. |
| L3 | Tested | Manually verified in QEMU. Works for intended use. |
| L4 | Documented | Public API has doc comments. Architecture explained. |
| L5 | Stable | Used by 2+ systems. API frozen. Bugs fixed quickly. |
| L6 | Public API | Versioned. Backward-compatible guarantees. RFC required to change. |
| L7 | Production Ready | Battle-tested. Performance measured. Security reviewed. |

---

## Current Subsystem Maturity

### Kernel

| Subsystem | Level | Notes |
|-----------|-------|-------|
| Bootloader (boot.s) | L5 | PAE, 4GB map, long mode — proven |
| Free-list allocator | L5 | Coalescing, 8MB — in use |
| Virtual memory | L4 | PML4, user/kernel split — documented |
| Process manager | L4 | TCB, 5 states — documented |
| Scheduler | L4 | Round-robin, preemptive — documented |
| Syscall ABI | L4 | 40+ calls — documented |
| ELF64 loader | L3 | Tested, works for static ELFs |
| IDT / TSS / Ring 3 | L5 | Proven by keyboard/mouse/timer |
| Capability system | L3 | Implemented, not battle-tested |

### Drivers

| Subsystem | Level | Notes |
|-----------|-------|-------|
| Framebuffer (VESA) | L5 | Core display path — proven |
| PS/2 Keyboard | L5 | In daily use |
| PS/2 Mouse | L4 | Works, not extensively tested |
| PC Speaker | L5 | Music engine + sound effects |
| SoundBlaster 16 | L3 | PCM works in QEMU |
| ATA/IDE | L3 | Snapshot works, no error recovery |
| RTL8139 NIC | L4 | ARP/UDP/TCP working in QEMU |
| Serial (COM1) | L5 | Proven debug path |

### Design & Language

| Subsystem | Level | Notes |
|-----------|-------|-------|
| NDL 1.0 | **L6** | Frozen. RFC required to change. |
| NCL / ALE | L5 | 35 terms, 3 levels, in use everywhere |
| NDL Inspector | L3 | Built, used for debugging |
| Dev Overlay | L3 | Built, used for performance |

### Platform

| Subsystem | Level | Notes |
|-----------|-------|-------|
| Canvas / Renderer | L5 | ClippedCanvas in use |
| Window Manager | L5 | All WM operations proven |
| Manifest system | L3 | 6 built-in manifests |
| Permission system | L3 | 18 types, auto-grant for system apps |
| Lifecycle (ALM) | L3 | launch/close/crash hooks wired |
| Event Bus | L3 | 64-slot queue, 30+ event kinds |
| Platform Services | L2 | Search + notify center — not battle-tested |
| VFS | L5 | Full CRUD, path normalization, proven |

### NovUI

| Subsystem | Level | Notes |
|-----------|-------|-------|
| App trait | L4 | All lifecycle hooks — documented |
| View tree | L3 | All constructors — needs more apps |
| Layout engine | L3 | Column/Row/Sidebar/Toolbar — needs more apps |
| Widget kinds | L3 | 12 widget types |
| State management | L3 | AppState + WidgetStateTable |
| Renderer | L3 | Paints via Canvas |
| NovUI Sandbox | L3 | All widgets shown, 8 sections |

### Applications

| App | Level | Notes |
|-----|-------|-------|
| File Explorer | L3 | Full NDL, WM integration |
| Settings | L3 | 5 sections, manual NDL (needs NovUI rebuild) |
| Terminal | L2 | Stub only |
| System Monitor | L2 | Stub with heap bar |
| NovUI Sandbox | L3 | Developer tool — working |

---

## Target Maturity for Alpha Release

| Subsystem | Current | Target |
|-----------|---------|--------|
| Kernel core | L5 | L5 ✅ |
| NDL | L6 | L6 ✅ |
| NovUI | L3 | L5 |
| Window Manager | L5 | L5 ✅ |
| Platform Layer | L3 | L4 |
| Settings (NovUI) | L3 | L5 |
| System Monitor (NovUI) | L2 | L4 |
| Terminal (NovUI) | L2 | L4 |
| File Explorer (NovUI) | L3 | L4 |

---

## Maturity Review Checklist

To advance from Ln to Ln+1:

**L2 → L3 (Implemented → Tested)**
- [ ] Works in QEMU without crashes
- [ ] Core functionality verified manually
- [ ] No known critical bugs

**L3 → L4 (Tested → Documented)**
- [ ] All public API has `///` doc comments
- [ ] Module has `//!` explanation
- [ ] Architecture note in `.kiro/` if it affects design
- [ ] Known limitations documented

**L4 → L5 (Documented → Stable)**
- [ ] Used by 2+ other subsystems
- [ ] API has been stable for 1+ release cycle
- [ ] Bugs fixed within 1 session
- [ ] Performance measured (Dev Overlay)

**L5 → L6 (Stable → Public API)**
- [ ] ADR filed for API decisions
- [ ] Version number assigned
- [ ] RFC required for changes (documented in Architecture Freeze)
- [ ] Migration guide template exists

**L6 → L7 (Public API → Production Ready)**
- [ ] Security review complete
- [ ] Performance benchmarked under load
- [ ] Edge cases documented and handled
- [ ] Used in production (real hardware or shipping product)
