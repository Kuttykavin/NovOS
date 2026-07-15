# NOV-STD-0002: Naming Conventions
**Status:** Active | **Date:** 2026-07-01

## Subsystem Naming

| Subsystem | Prefix | Example |
|-----------|--------|---------|
| NDL | `ndl::` | `ndl::color::VOID`, `ndl::accent()` |
| NovUI | `novui::` | `novui::app::App`, `novui::view::View` |
| Platform | `platform::` | `platform::events::publish()` |
| Window Manager | `wm::` | `wm::open()`, `wm::WinId` |
| Apps | `apps::` | `apps::settings::open()` |
| NCL/ALE | `ncl::` | `ncl::translate()`, `ncl::term()` |

## App IDs (Reverse Domain)

```
nov.files         — File Explorer
nov.settings      — Settings
nov.terminal      — Terminal
nov.monitor       — System Monitor
nov.garage        — Garage
nov.diagnostics   — Diagnostics
nov.sandbox       — NovUI Sandbox (developer)
nov.about         — About NovOS
```

Third-party apps use their own domain:
```
com.example.myapp
io.github.username.appname
```

## Event Names

Events follow: `Noun + Verb (past tense)`
```rust
OBDConnected
OBDDisconnected
VehicleSelected
ThemeChanged
WindowOpened
WindowClosed
AppLaunched
AppCrashed
NetworkConnected
```

## File Names

```
mod.rs          — module entry point
manifest.rs     — manifest subsystem
lifecycle.rs    — lifecycle subsystem
file_explorer.rs — file explorer app
boot_anim.rs    — boot animation
```

## RFC / ADR / Standard Numbers

```
RFC-0001  — four digit, zero-padded
ADR-0001  — four digit, zero-padded
NOV-STD-0001 — four digit, zero-padded
NEP-0001  — NovOS Enhancement Proposal
```
