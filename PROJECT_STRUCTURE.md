# NovOS Project Structure

NovOS is a monolithic, bare-metal operating system. To ensure high maintainability, the source tree is strictly organized. This document explains where everything lives and the dependency flow.

## The Dependency Rule
Code dependencies only flow in one direction:
`Kernel -> Services/Platform -> NDL -> NovUI -> Applications`

Applications **cannot** access raw hardware drivers. They must use `novui` and `platform` abstractions.

## Root Directory

- `src/` — All Rust source code for the OS.
- `tools/` — Build tools, QEMU runner scripts, and host utilities.
- `docs/` — NDL specifications, NVM guidelines, and design docs.
- `novos-rfcs/` — Architecture Decision Records and RFCs.

## `src/` Overview

### 1. The Kernel & Hardware Abstraction
- `src/main.rs` — The kernel entry point (`_start`) and main event loop.
- `src/memory/` — The heap allocator and paging setup.
- `src/interrupts/` — IDT, PIC, and hardware interrupt handlers.
- `src/framebuffer/` — Raw pixel writing and double buffering.
- `src/ata.rs`, `src/usb.rs`, `src/sb16.rs` — Hardware drivers.

### 2. Automotive Subsystems
- `src/obd/` — ELM327 driver, AT command sequence, and virtual ECU simulation.
- `src/voice/` — The NOV keyword engine and voice command processor.
- `src/nov/` — Garage DB, persistent object storage, and intelligence models.

### 3. The Platform & Runtime
- `src/platform/` — Core OS services (VFS, IPC, Permissions, Mime types).
- `src/runtime/` — The app lifecycle manager, process registry, and capability-based security.
- `src/objects/` — The living object store (versioned state management).
- `src/fs/` — Virtual File System mapped to the ATA disk driver.

### 4. The Presentation Layer
- `src/ndl/` — NovOS Design Language. Tokens, themes, typography, and motion physics.
- `src/ui/` — (Legacy) Shell UI, Boot animation, and initial desktop implementation.
- `src/novui/` — **(Active)** NovUI 2.0. The declarative GUI framework using the Builder pattern. Includes `components/` for widgets and layouts.

### 5. Applications
- `src/apps/` — First-party applications built using `novui`.
  - `explorer.rs` — Navigator.
  - `garage.rs` — Vehicle and build management.
  - `showcase.rs` — The NovUI component validation app.
  - `settings.rs` — OS settings.
