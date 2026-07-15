# NovOS 1.0 Product Specification

**Version:** 1.0-draft  
**Date:** 2026-07-01  
**Status:** Living document — updated as subsystems complete

---

## What NovOS Is

NovOS is a complete desktop operating system designed for people who love cars.

It is NOT:
- A Linux distribution
- A themed version of another OS
- An automotive diagnostic tool
- An educational OS
- A game or infotainment system

It IS:
- A bare-metal x86_64 operating system written in Rust
- A complete desktop platform capable of replacing a traditional OS
- An automotive-inspired design system (NDL) applied to everyday computing
- A platform for third-party developers to build native automotive apps

The automotive identity enhances the experience. It never reduces usability.

---

## The NovOS Ecosystem

```
NovOS
│
├── NDL          NovOS Design Language (design system)
├── ALE          Automotive Language Engine (terminology)
├── NovUI        Application Framework (app building blocks)
├── NovKit       Developer SDK (compile, debug, ship)
├── NOV AI       System Intelligence (assistant + automation)
├── NovStore     App Store (discover, install, update)
├── NovPkg       Package Format (.novapp)
├── NovCloud     Optional sync service (future)
└── NovDocs      Developer Documentation (docs.novos.dev)
```

---

## Subsystem Registry

Every subsystem tracked here. No movement to "next" until current is solid.

Status codes:
- 🟢 Complete — ships in NovOS 1.0
- 🟡 In Progress — actively being built
- 🔴 Not Started — defined, not yet built
- ⚫ Future — post 1.0

---

## LAYER 1: Kernel

| Subsystem | Status | Notes |
|-----------|--------|-------|
| x86_64 bootloader (Multiboot2) | 🟢 | PAE, 4GB identity map, long mode |
| Memory — free-list allocator | 🟢 | 8MB heap, coalescing, alloc+dealloc |
| Memory — virtual (per-process page tables) | 🟢 | PML4, user/kernel split |
| Process manager | 🟢 | TCB, 5 states, capabilities |
| Scheduler — round-robin preemptive | 🟢 | Timer IRQ, context switch |
| Context switching | 🟢 | Full register save/restore via ISR |
| TSS + Ring 3 support | 🟢 | GDT extended, user segments |
| Syscall interface | 🟢 | 40+ calls, SYSCALL MSR + INT 0x80 |
| ELF64 loader | 🟢 | PT_LOAD, user stack, BSS zero |
| Interrupt handling | 🟢 | IDT, PIC, keyboard/mouse/timer/SB16 |
| Panic handler | 🟢 | Serial output, halt |
| Timer | 🟢 | ~100Hz PIT, tick counter |
| Capability system | 🟢 | Per-process caps, kernel bypass |
| Memory — buddy/slab allocator | ⚫ | Post 1.0 — free-list sufficient now |

**Layer 1 verdict: 🟢 Solid. Do not revisit until Layer 2 requires it.**

---

## LAYER 2: Drivers

| Subsystem | Status | Notes |
|-----------|--------|-------|
| VGA text mode (fallback) | 🟢 | 80×25, colored output |
| Framebuffer (VESA 800×600×32) | 🟢 | Pixel-level, full color |
| PS/2 Keyboard | 🟢 | Scancode translation, shift |
| PS/2 Mouse | 🟢 | X/Y/buttons, cursor |
| PC Speaker | 🟢 | Tone generation, music engine |
| SoundBlaster 16 | 🟢 | 16-bit DMA, 44100Hz PCM, double-buffer |
| ATA/IDE disk | 🟢 | Read/write, VFS persistence |
| RTL8139 NIC | 🟢 | PCI detect, DMA ring, send/recv |
| Serial (COM1) | 🟢 | Debug output + keyboard input |
| USB host controller | 🟡 | PCI detection done, enumeration pending |
| USB HID (keyboard/mouse) | 🔴 | Needs USB stack completion |
| USB storage | ⚫ | Post 1.0 |
| USB audio | ⚫ | Post 1.0 |
| Driver framework (register/load/unload) | 🔴 | Dynamic drivers — post 1.0 |

**Layer 2 verdict: 🟡 Sufficient for 1.0. USB needed for OBD-II hardware.**

---

## LAYER 3: Core Services

| Subsystem | Status | Notes |
|-----------|--------|-------|
| VFS (virtual filesystem) | 🟢 | INode tree, full CRUD, path normalization |
| ATA persistence | 🟢 | Snapshot to disk, restore on boot |
| Network stack | 🟢 | Ethernet, ARP, IPv4, UDP, TCP, HTTP |
| OBD-II (virtual ELM327) | 🟢 | Virtual ECU, PID simulation, DTCs |
| OBD-II (hardware ELM327) | 🟡 | COM2 probe works, needs USB for real adapter |
| Filesystem permissions | 🔴 | owner/group/rwx — needed for multi-user |
| Multi-user / login | 🔴 | Single user for 1.0 |
| ACPI (shutdown/reboot/sleep) | 🔴 | Needed for proper power management |
| SMP (multi-core) | ⚫ | Post 1.0 |

---

## LAYER 4: NDL — NovOS Design Language

**Status: 🟢 NDL 1.0 FROZEN**

| Engine | Status | Notes |
|--------|--------|-------|
| Design Principles (10) | 🟢 | Written, ship with OS |
| Color System | 🟢 | Surfaces, borders, text, 6 accents |
| Typography System | 🟢 | 7 type roles, scaled rendering |
| Motion Engine | 🟢 | 5 easing curves, named timing |
| Sound Engine | 🟢 | 15 named sounds, acoustic identity |
| Component Library (15) | 🟢 | Proven by File Explorer |
| NDL Inspector | 🟢 | Ctrl+Shift+I, DevTools equivalent |
| Accent Engine | 🟢 | Single accent, 6 choices, persistent |
| Icon System | 🔴 | Pixel icons for all system elements |
| Wallpaper Engine | ⚫ | Post 1.0 |
| Accessibility layer | 🔴 | High contrast, large text, color blind |
| NDL 1.1 | 🔴 | After 3+ apps built and gaps found |

**NDL Rule: No new components until a real app requires them.**

---

## LAYER 5: ALE — Automotive Language Engine

**Currently lives in NCL (src/ncl/mod.rs)**

| Feature | Status | Notes |
|---------|--------|-------|
| Vocabulary (35 terms, 3 levels) | 🟢 | Beginner/Enthusiast/Professional |
| Term translation | 🟢 | All output through NCL |
| Dashboard labels (NCL) | 🟢 | RPM/Engine Speed, MIL/CEL, etc. |
| App names (NCL) | 🟢 | Terminal/Workshop Console/etc. |
| Notification translation | 🟢 | Priority-aware |
| AI response translation | 🟢 | NOV assistant uses ALE |
| Search suggestions | 🔴 | ALE-aware search |
| Voice command translation | 🔴 | "Hey NOV" uses ALE |
| Help text translation | 🔴 | In-app help through ALE |
| ALE own subsystem (src/ale/) | 🔴 | Refactor out of NCL |

---

## LAYER 6: Window Manager

**Status: 🔴 CRITICAL GAP — Building next**

Current state: Floating windows drawn manually. No real WM.

| Feature | Status | Notes |
|---------|--------|-------|
| Window registration | 🔴 | Apps register with WM |
| Z-order management | 🔴 | Click-to-front, stacking |
| Focus management | 🔴 | Active window, keyboard routing |
| Window minimize | 🔴 | Dock integration |
| Window maximize | 🔴 | Full content area |
| Window resize | 🔴 | Drag-to-resize handles |
| Window snap | 🔴 | Drag to edge = half-screen |
| Window animations | 🔴 | NDL motion integration |
| Dock / taskbar | 🔴 | Running apps, pinned apps |
| Multiple desktops | ⚫ | Post 1.0 |
| Transparency/blur | ⚫ | Post 1.0 (requires compositor) |
| Compositor (separate process) | ⚫ | Post 1.0 |

---

## LAYER 7: Core Applications

**Rule: Every app built with NDL only. No raw framebuffer calls.**

| App | NDL Name | ALE Name | Status |
|-----|----------|----------|--------|
| File Explorer | Files | Parts Bay | 🟡 Built, needs WM integration |
| Settings | Settings | Garage Settings | 🔴 |
| Terminal | Terminal | Workshop Console | 🔴 |
| System Monitor | System Monitor | System Health | 🔴 |
| Garage | Garage | Garage | 🔴 (move from UI layer) |
| Diagnostics | Diagnostics | Diagnostics | 🔴 (move from UI layer) |
| Calculator | Calculator | Calculator | 🔴 |
| Calendar | Calendar | Calendar | 🔴 |
| Browser | Browser | Navigator | ⚫ Post 1.0 |
| Media Player | Media Player | Sound System | ⚫ Post 1.0 |
| Text Editor | Editor | Blueprint Editor | ⚫ Post 1.0 |

---

## LAYER 8: NovUI — Application Framework

**Status: 🔴 Not Started**

Enables third-party developers to build NDL-native apps.

```rust
// What building a NovOS app should look like:
let app = App::new("Garage Tracker");
let win = Window::new("My Vehicles");
let sidebar = Sidebar::new();
sidebar.add_item("All Vehicles", "/garage");
let list = List::new();
for car in garage.vehicles() {
    list.add(Card::new(&car.name).subtitle(&car.status));
}
let btn = Button::primary("Add Vehicle");
```

| Component | Status |
|-----------|--------|
| App lifecycle (init/run/quit) | 🔴 |
| Window creation API | 🔴 |
| Event routing (keyboard/mouse) | 🔴 |
| NDL component bindings | 🔴 |
| Layout engine | 🔴 |
| State management | 🔴 |

---

## LAYER 9: NovKit — Developer SDK

**Status: 🔴 Not Started**

| Tool | Status |
|------|--------|
| Build system (cargo-based) | 🔴 |
| .novapp package format | 🔴 |
| App signing | 🔴 |
| NDL Inspector integration | 🟢 (built) |
| Developer mode toggle | 🔴 |
| Crash reporter | 🔴 |
| Performance profiler | 🔴 |
| NovDocs (docs.novos.dev) | 🔴 |

---

## LAYER 10: NOV AI — System Intelligence

**Current state: Rule-based automotive Q&A in src/nov/**

| Feature | Status | Notes |
|---------|--------|-------|
| Automotive Q&A (keyword rules) | 🟢 | 10+ topics |
| OBD-II code lookup | 🟢 | 13 codes |
| Service schedule generation | 🟢 | Mileage-based |
| Voice keyword detection | 🟢 | "hey nov" prefix |
| System commands via AI | 🔴 | "open files", "show CPU" |
| AI-powered search | 🔴 | Natural language → results |
| Crash analysis | 🔴 | "why did this fail?" |
| Log analysis | 🔴 | "what happened yesterday?" |
| Real AI model (LLM) | ⚫ | Requires network + cloud |

---

## LAYER 11: Search

**Status: 🔴 Not Started**

One search for everything.

| Feature | Status |
|---------|--------|
| Ctrl+Space global trigger | 🔴 |
| App search | 🔴 |
| File search | 🔴 |
| Settings search | 🔴 |
| NOV AI natural language | 🔴 |
| OBD-II code search | 🔴 |
| ALE-aware results | 🔴 |

---

## LAYER 12: Notification Framework

**Current state: Toast overlay, no history, no actions**

| Feature | Status |
|---------|--------|
| Toast display (NDL) | 🟢 |
| Notification queue | 🟢 |
| Priority levels (Info/Warn/Critical) | 🟢 |
| Notification history | 🔴 |
| Action buttons in notifications | 🔴 |
| App-level notification API | 🔴 |
| Do Not Disturb | 🔴 |

---

## LAYER 13: NovStore + NovPkg

**Status: ⚫ Post 1.0**

| Feature | Status |
|---------|--------|
| .novapp package format | 🔴 |
| novpkg CLI (install/remove/update) | 🔴 |
| Package signing | ⚫ |
| NovStore UI | ⚫ |
| Developer submission portal | ⚫ |

---

## LAYER 14: Recovery + System Health

**Status: 🔴 Not Started**

| Feature | Status |
|---------|--------|
| Kernel panic → crash dump | 🔴 |
| Recovery mode | 🔴 |
| Safe mode | 🔴 |
| System restore | 🔴 |
| Boot repair | 🔴 |
| Crash reporter | 🔴 |

---

## LAYER 15: Accessibility

**Status: 🔴 Not Started — NDL must define these**

| Feature | Status |
|---------|--------|
| High contrast mode | 🔴 |
| Large text mode | 🔴 |
| Reduced motion | 🔴 |
| Color blind modes | 🔴 |
| Keyboard-only navigation | 🔴 |
| Screen reader hooks | ⚫ Post 1.0 |

---

## NovOS 1.0 Release Criteria

The following must ALL be 🟢 before NovOS 1.0 ships:

### Must Have
- [ ] Window Manager (basic — move/minimize/maximize/z-order)
- [ ] Dock / Taskbar
- [ ] File Explorer (complete)
- [ ] Settings app (complete)
- [ ] Terminal app (complete)
- [ ] System Monitor (complete)
- [ ] Garage app (moved out of kernel UI)
- [ ] Diagnostics app (moved out of kernel UI)
- [ ] Notification history
- [ ] Global search (Ctrl+Space)
- [ ] ACPI shutdown/reboot
- [ ] NDL 1.0 icon system
- [ ] Accessibility: high contrast + large text

### Nice to Have (1.0 if time allows)
- [ ] Calculator
- [ ] Calendar
- [ ] NovUI framework (basic)
- [ ] .novapp format

### Post 1.0
- [ ] Browser
- [ ] NovStore
- [ ] NovCloud
- [ ] SMP
- [ ] Compositor
- [ ] Real LLM integration

---

## Build Discipline Rules

1. **No feature without a spec entry** — if it's not in this document, don't build it
2. **No layer skipping** — a layer 7 app can't ship if layer 6 (WM) is broken
3. **NDL 1.0 frozen** — no new components without 2+ apps requiring them
4. **Every app through NDL** — zero raw framebuffer calls in application code
5. **All text through ALE** — zero hardcoded user-visible strings in apps
6. **Ship solid, not soon** — a complete File Explorer beats 5 broken ones

---

## What We Build Next (Ordered)

```
1. Window Manager           ← CURRENT PRIORITY
   Unblocks: all apps, WM animations, dock

2. Dock + Taskbar
   Unblocks: app switching, running apps display

3. Settings App
   Unblocks: accent picker, NCL level selector, sound toggle

4. Terminal App
   Proves: Mono typography, input handling at scale

5. System Monitor
   Proves: Gauge component, real-time data, ProgressBar

6. Global Search
   Proves: ALE search, NOV AI integration

7. NovUI Framework
   Unblocks: third-party developers
```

---

*"Stop adding random features. Build every subsystem solid before moving forward."*

*NovOS 1.0 — Premium desktop computing, inspired by automotive excellence.*
