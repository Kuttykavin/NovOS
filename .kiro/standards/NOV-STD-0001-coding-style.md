# NOV-STD-0001: Coding Style
**Status:** Active | **Date:** 2026-07-01

## Module Structure

Every module follows this order:
```rust
//! Module doc comment — what it does, how it fits
//! Example usage if applicable

// 1. External imports
use alloc::...;
use spin::Mutex;

// 2. Internal imports (crate::)
use crate::ndl::...;

// 3. Constants
const MAX_SIZE: usize = 64;

// 4. Type aliases
pub type WinId = u32;

// 5. Enums
pub enum State { ... }

// 6. Structs
pub struct Manager { ... }

// 7. Implementations
impl Manager { ... }

// 8. Global statics
pub static MANAGER: Mutex<Manager> = ...;

// 9. Public API functions
pub fn init() { ... }
pub fn open() { ... }
```

## Naming Conventions

| Thing | Convention | Example |
|-------|------------|---------|
| Types | PascalCase | `AppRunner`, `WidgetKind` |
| Functions | snake_case | `open_window()`, `handle_click()` |
| Constants | SCREAMING_SNAKE | `MAX_EVENTS`, `NDL_VERSION` |
| Statics | SCREAMING_SNAKE | `PROCESS_TABLE`, `FB` |
| Modules | snake_case | `file_explorer`, `novui` |
| Files | snake_case | `mod.rs`, `boot_anim.rs` |

## Comments

```rust
//! Module-level doc — appears in generated docs
/// Public item doc — appears in generated docs
// Internal comment — implementation notes
```

Every `pub` item must have a `///` doc comment.
No `// TODO` in production code — file an RFC instead.

## Error Handling

```rust
// Prefer explicit errors over panics
pub fn open(path: &str) -> Result<(), &'static str> { ... }

// Never use unwrap() in a hot path
// Only use expect() if the invariant is truly guaranteed
```

## Unsafe Code

Every `unsafe` block must have a comment:
```rust
// SAFETY: The pointer is valid because [reason].
unsafe { ... }
```
