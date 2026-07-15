# NovOS Alpha Architecture Freeze
**Version:** Alpha 1.0
**Date:** 2026-07-01
**Status:** Active

---

## What This Document Means

An "Architecture Freeze" does NOT mean these subsystems are perfect.
It means they are **stable enough to build on**.

From this point forward:
- Changes to frozen subsystems require an RFC
- Breaking changes require an RFC + migration guide + version bump
- Additions are allowed without RFC if they don't break existing APIs
- Removals are never allowed without a deprecation period

This is how real platforms mature.

---

## Subsystem Status

| Subsystem | Status | Freeze Level | RFC Required for Changes |
|-----------|--------|--------------|--------------------------|
| Kernel (memory, scheduler, process, syscalls) | ✅ **Frozen** | Hard | Yes |
| Bootloader (boot.s, Multiboot2) | ✅ **Frozen** | Hard | Yes |
| ELF64 Loader | ✅ **Frozen** | Hard | Yes |
| Virtual Memory (vmem) | ✅ **Frozen** | Hard | Yes |
| IDT / TSS / Ring 3 | ✅ **Frozen** | Hard | Yes |
| VFS (filesystem API) | ✅ **Frozen** | Soft | Yes for API, No for internals |
| NDL 1.0 (Design Language) | ✅ **Frozen** | Hard | Yes — NDL version bump required |
| Canvas / Renderer API | ✅ **Frozen** | Hard | Yes |
| ClippedCanvas | ✅ **Frozen** | Hard | Yes |
| Window Manager (WM API) | ✅ **Frozen** | Soft | Yes for public API |
| NCL / ALE (translation layer) | 🟢 **Stable** | Soft | No for new terms, Yes for API changes |
| NovUI (App trait, View, Widget, Layout) | 🟡 **Stabilizing** | Soft | Pending Settings rewrite |
| App Lifecycle (ALM) | 🟡 **Stabilizing** | Soft | After NovUI stable |
| Event Bus (platform/events) | 🟡 **Stabilizing** | Soft | After Settings + Monitor |
| Manifest system | 🟡 **Stabilizing** | Soft | After NovUI stable |
| Permission system | 🟡 **Stabilizing** | Soft | After Manifest stable |
| Platform Services (Search, Notify) | 🔴 **In Progress** | None | N/A — still evolving |
| Network stack | 🟢 **Stable** | Soft | No for internals |
| OBD-II (ELM327) | 🟢 **Stable** | Soft | No for virtual, Yes for hardware API |

---

## Freeze Levels

**Hard Freeze** — Breaking changes are not allowed under any circumstances.
Additions are allowed only if fully backward compatible.

**Soft Freeze** — Breaking changes require RFC + deprecation period.
The API is considered stable but improvements are still happening.

**Stable** — Actively maintained. New features welcome without RFC.
Breaking changes require notice.

**Stabilizing** — Being proven through real applications.
Will be frozen after 2+ apps are built on it.

**In Progress** — Still evolving. Not ready for external dependencies.

---

## The Path to Beta

NovOS moves from Alpha to Beta when:

- [ ] NovUI is proven by 3 rebuilt apps (Settings, Monitor, Terminal)
- [ ] Event Bus is proven by 2+ cross-app events
- [ ] Manifest system covers all built-in apps
- [ ] Lifecycle Manager handles crash + recovery for all apps
- [ ] Platform Services (Search, Notifications) are stable
- [ ] All frozen subsystems have passing manual verification
- [ ] Engineering Constitution is followed for all new code

---

## Dependency Map

```
Hardware
  └── Kernel (Hard Frozen)
        ├── Drivers (Framebuffer, Keyboard, Mouse, Audio, Network, Disk)
        ├── VFS (Frozen)
        └── System Services
              ├── NDL 1.0 (Hard Frozen)
              │     └── Canvas / Renderer (Hard Frozen)
              ├── NCL / ALE (Stable)
              ├── Window Manager (Frozen)
              └── Platform Layer (Stabilizing)
                    ├── Manifest
                    ├── Permissions
                    ├── Lifecycle (ALM)
                    ├── Event Bus
                    └── Services
                          └── NovUI (Stabilizing)
                                └── Applications
```

The kernel must never depend on anything above it.
NovUI must never depend on anything below Canvas.
Applications must never call below NovUI.

---

## Version Contract

| Component | Current Version | Stability |
|-----------|----------------|-----------|
| NovOS | 0.3 (pre-alpha) | Unstable |
| NDL | 1.0 | Frozen |
| NovUI | 0.1 | Stabilizing |
| ALE | 1.0 | Stable |
| WM API | 0.1 | Soft Frozen |
| Canvas API | 1.0 | Hard Frozen |
| App trait | 0.1 | Stabilizing |

**When NovUI reaches 1.0:** Settings, Monitor, and Terminal are all rebuilt using it.
**When NovOS reaches 1.0:** All Alpha subsystems are at Soft Frozen or higher.
