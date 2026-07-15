# NovOS Development Roadmap

## Architecture

```
NovOS
│
├── Kernel
│   ├── Memory (Free-list allocator, 8MB heap)
│   ├── Scheduler (Round-robin, preemptive)
│   ├── Process Manager (TCB, capabilities)
│   ├── Virtual Memory (Per-process page tables)
│   ├── Syscall Interface (40+ calls)
│   └── ELF Loader
│
├── Drivers
│   ├── VGA (text fallback)
│   ├── Framebuffer (800×600×32 VESA)
│   ├── Keyboard (PS/2)
│   ├── Mouse (PS/2)
│   ├── PC Speaker
│   ├── SoundBlaster 16 (PCM audio)
│   ├── ATA (disk)
│   └── RTL8139 (network)
│
├── Filesystem (VFS + ATA persistence)
│   ├── INode tree (Arc<Mutex<INode>>)
│   ├── Path normalization
│   └── ATA snapshot persistence
│
├── Networking
│   ├── Ethernet (RTL8139)
│   ├── ARP
│   ├── IPv4
│   ├── UDP
│   ├── TCP
│   └── HTTP (client + server)
│
└── NDL 1.0 — FROZEN
    ├── Color System
    ├── Spacing Scale
    ├── Motion Engine
    ├── Sound Engine
    ├── Typography System (7 roles)
    ├── Component Library (15 components)
    ├── NDL Inspector
    ├── 10 Design Principles
    └── ALE (via NCL)
```

---

## NDL Version Contract

```
NovOS 0.3  →  NDL 1.0  (current)
NovOS 0.4  →  NDL 1.1  (after File Explorer + Settings built)
NovOS 0.5  →  NDL 1.2  (after Browser + Terminal built)
NovOS 1.0  →  NDL 2.0  (full platform release)
```

NDL is versioned independently. The kernel does not care about NDL version.
Applications declare which NDL version they target.

---

## NDL 1.0 Feature Freeze Rules

1. No new NDL components unless a real application requires them
2. Every first-party NovOS app must be built exclusively with NDL
3. NDL only grows when multiple applications reveal the same missing pattern
4. Applications never call raw framebuffer functions directly
5. All text through NCL (ALE). All visuals through NDL.

---

## Phase 2 — Core Applications (CURRENT PHASE)

Build every app with NDL. Each app proves the design system works.
If a component is missing, add it to NDL — document why.

### Priority order (based on what users need most):

| # | App | NDL Components Needed | Status |
|---|-----|----------------------|--------|
| 1 | File Explorer | Window, Sidebar, ListItem, Toolbar | 🔨 Next |
| 2 | Settings | Window, Tabs, Toggle, Slider, Card | ⏳ |
| 3 | Terminal | Window, Mono type, input | ⏳ |
| 4 | System Monitor | Window, ProgressBar, Badge, Gauge | ⏳ |
| 5 | Garage App | Window, Card, Sidebar, Badge | ⏳ |
| 6 | Diagnostics | Window, Gauge, StatusDot, Toast | ⏳ |
| 7 | Calculator | Window, Button grid, Display | ⏳ |
| 8 | Calendar | Window, Grid layout | ⏳ |

### What we learn from each app:
- File Explorer → reveals if ListItem + Sidebar are correct
- Settings → reveals if Toggle + Slider + Tabs work at scale
- Terminal → reveals if Mono type + input pattern is complete
- System Monitor → reveals if Gauge component needs more options
- Garage → reveals if Card selection + detail view is complete

---

## Phase 3 — Platform

Once core apps are built and NDL is proven:

- [ ] NDL Developer Kit (App::new(), Widget declarative API)
- [ ] Package Manager (novpkg)
- [ ] App Store framework
- [ ] Developer documentation (NDL Specification)
- [ ] SDK for third-party NovOS apps

---

## Phase 4 — Ecosystem

- [ ] Third-party app support (ELF + NDL)
- [ ] Plugin framework
- [ ] Community accent packs (NDL-compliant)
- [ ] Cloud sync (optional)
- [ ] OBD-II hardware integration
- [ ] USB stack completion

---

## ALE (Automotive Language Engine) Expansion

Currently ALE lives in NCL. It needs to become its own subsystem:

```
ALE
├── Vocabulary (35 terms, 3 levels)     ← done
├── Synonyms                            ← done
├── Abbreviations                       ← done
├── AI Responses (NOV assistant)        ← done
├── Notifications                       ← done (NCL::notify)
├── Search suggestions                  ← pending
├── Voice commands                      ← pending
└── Help text                           ← pending
```

Everything asks ALE: "How should I say this?" — not "What should I display?"

---

## Current File Structure

```
src/
├── main.rs              kernel entry
├── boot.s               x86_64 assembly boot
├── memory/              free-list allocator
├── interrupts/          IDT, TSS, context switch
├── process/             TCB, process table
├── scheduler/           round-robin scheduler
├── syscall/             40+ syscall ABI
├── vmem/                per-process page tables
├── elf/                 ELF64 loader
├── fs/                  VFS + ATA persistence
├── net/                 TCP/IP stack
├── obd/                 ELM327 OBD-II
├── keyboard/            PS/2 driver
├── mouse/               PS/2 mouse
├── speaker/             PC speaker + music
├── sb16/                SoundBlaster 16 PCM
├── framebuffer/         VESA framebuffer
├── font.rs              8×16 bitmap font
├── ncl/                 NovOS Communication Layer (ALE)
├── ndl/                 NovOS Design Language 1.0 (FROZEN)
│   ├── principles.rs
│   ├── motion.rs
│   ├── sound.rs
│   ├── typography.rs
│   ├── components.rs
│   └── inspector.rs
├── ui/
│   ├── mod.rs           main dashboard + window manager
│   ├── shell.rs         NOV interactive shell
│   └── boot_anim.rs     NDL-compliant boot animation
├── nov/                 NOV AI assistant + garage DB
├── capability.rs        kernel capability tokens
├── objects.rs           living objects system
├── voice.rs             voice keyword engine
├── timer.rs             system tick counter
├── assets/              car sprite + audio samples
└── [hardware drivers]
```

---

## Completion Assessment (Updated)

| Layer | Status | % |
|-------|--------|---|
| Hardware drivers | Complete | 90% |
| Kernel (memory, scheduler, process) | Complete | 85% |
| Virtual memory + ELF loader | Complete | 80% |
| Syscall ABI | Complete | 75% |
| Filesystem | Complete | 85% |
| Networking | Working | 75% |
| NDL 1.0 | FROZEN | 100% |
| NCL / ALE | Working | 70% |
| Core Applications | Not started | 0% |
| Developer SDK | Not started | 0% |
| OBD-II hardware | Virtual only | 30% |

**Overall: ~78% of a complete OS platform**

The missing 22% is almost entirely:
1. Core applications (File Explorer, Settings, Terminal, etc.)
2. Developer SDK
3. Real hardware OBD-II
4. Package manager
