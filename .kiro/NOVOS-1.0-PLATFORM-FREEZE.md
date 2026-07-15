# NovOS 1.0 Platform Freeze

**Date:** July 2026
**Status:** 🧊 FROZEN

This document establishes the official API freeze for the NovOS 1.0 core platform architecture. As the operating system transitions from research and invention to an active, expanding ecosystem, the foundational interfaces listed here must remain stable to support backward compatibility and predictable behavior for applications and platform services.

## Frozen Interfaces

### 1. Ignition Kernel Public Interfaces
- The kernel syscall and hardware abstraction boundaries are frozen.
- Memory management (128MB PAE limits), scheduling, and process lifecycle conventions are locked.
- Changes to core drivers (PCI, ATA, VESA) must not break existing interfaces.

### 2. NovRuntime APIs
- The `NovRuntime` architecture (Loader, Security, IPC, Events, Session, Permissions, Services) is frozen.
- The IPC payload schema and naming conventions (e.g., `pkg.installed`, `sys.shutdown`) are stable.
- Applications must assume these core runtime capabilities will behave consistently.

### 3. NovPack Manifest Schema (v1)
- The Application Manifest (`manifest.toml`) schema is frozen at version 1.
- Required fields: `id`, `name`, `version`, `icon`, `entry_point`, `permissions`, `dependencies`.
- New fields must be strictly additive and optional to ensure `v1` parsers remain valid.

### 4. NovUI Core Widgets
- Core NDL layout and widget components (`Navigator`, `ScrollView`, `GridView`, `TreeView`, `ListView`, `SplitView`, `Toolbar`) are frozen.
- Their behavioral contracts and drawing expectations are locked.

### 5. NDL Design Tokens
- Colors (`color::*`), typography (`TypeRole`), spacing metrics (`spacing::*`), and visual motifs (e.g., component borders, shadows, glassmorphism approximations) are frozen.
- All new platform and third-party UI development MUST utilize these exact tokens to maintain a unified aesthetic.

### 6. Nova Command Interface
- The Nova launcher's integration pattern and search result data structures (`NovaResult`, `ResultKind`, `NovaAction`) are frozen.

## Governance Rule
From this point onward, any modifications to these systems should be strictly **additive**. If an architectural flaw necessitates a breaking change, it requires a formal Architecture Decision Record (ADR) and explicit CTO approval prior to implementation.
