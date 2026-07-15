# NovOS Milestone History

*Not a roadmap. A history.*
*The record of how NovOS evolved from idea to platform.*

---

## M0 — Kernel Boots
**Date:** Early 2026
**What happened:** First successful x86_64 bare-metal boot in QEMU.
Multiboot2 header, PAE page tables, long mode transition, BSS zero, `kernel_main` reached.
**Why it mattered:** Proof that the foundation was viable.

---

## M1 — Framebuffer Active
**Date:** Early 2026
**What happened:** VESA framebuffer initialized. First pixel drawn. Custom 8×16 bitmap font rendering.
**Why it mattered:** The OS could now communicate visually.

---

## M2 — Interactive Shell
**Date:** Early 2026
**What happened:** PS/2 keyboard driver, scancode translation, `NOV > ` shell prompt, command processing.
**Why it mattered:** The OS became interactive. A human could talk to it.

---

## M3 — NDL 1.0 Established
**Date:** 2026-06-15 (approx)
**What happened:** NovOS Design Language frozen at version 1.0.
Color engine, spacing, typography (7 roles), motion (5 easings),
sound (15 named sounds), 15 components, NDL Inspector.
**Why it mattered:** The OS had a visual identity. Not a theme — a design language.
Every pixel now followed a system instead of being chosen ad hoc.

---

## M4 — Window Manager Operational
**Date:** 2026-06-20 (approx)
**What happened:** Full WM with move, resize, minimize, maximize, snap, z-order, dock/taskbar.
**Why it mattered:** NovOS became a desktop OS. Multiple windows. Real app management.

---

## M5 — NovUI Pipeline Complete
**Date:** 2026-07-01
**What happened:** Full declarative UI framework implemented.
`App::build() → View Tree → Layout Engine → Renderer → Canvas → Framebuffer`
App trait with all lifecycle hooks. View tree. 12 widget kinds. Layout engine (no hardcoded positions).
State management (AppState + WidgetStateTable). NovUI Sandbox proving all widgets.
**Why it mattered:** NovOS stopped being "a kernel with UI code" and became a platform.
Apps now describe WHAT they want, not HOW to draw it.

---

## M6 — First Production App Rebuilt on NovUI
**Date:** 2026-07-01
**What happened:** Settings app completely rewritten as a proper `App` trait implementation.
`build()` is pure. `on_event()` owns all mutation. RFC-0005 compliant.
Stable widget IDs. ALE everywhere. Full lifecycle hooks.
**Why it mattered:** Architecture validation. NovUI isn't theoretical — it hosts a real application.
Every future app starts from this proof, not from speculation.

---

## Upcoming Milestones

| ID | Milestone | Version | Status |
|----|-----------|---------|--------|
| M7 | System Monitor validates live rendering | Alpha 0.3 | ✅ Complete |
| M8.1 | Terminal — interactive (typing, cursor, backspace, history) | Alpha 0.4 | 🔨 Next |
| M8.2 | Terminal — rendering (scroll, ANSI colors, resize) | Alpha 0.4 | ⏳ |
| M8.3 | Terminal — integration (shell, task dispatcher) | Alpha 0.4 | ⏳ |
| M9 | File Explorer rebuilt on NovUI | Alpha 0.5 | 🔴 |
| M10 | Global Search (Ctrl+Space, everything) | Alpha 0.5 | 🔴 |
| M11 | Notification Center (full, not just toasts) | Alpha 0.5 | 🔴 |
| M12 | Package System (.novapp format) | Beta 0.1 | 🔴 |
| M13 | NovKit scaffold (developer SDK) | Beta 0.1 | 🔴 |
| M14 | NovOS Alpha RC | Alpha 1.0 | 🔴 |
| M15 | First third-party NovOS app | Beta | 🔴 |
| M16 | NovOS 1.0 | 1.0 | 🔴 |
