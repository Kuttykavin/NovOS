# Contributing to NovOS

Thank you for your interest in contributing to NovOS! As an ambitious project aiming to reinvent the automotive software ecosystem from scratch, we need systems engineers, designers, and enthusiasts.

## How Can I Contribute?

### 1. Reporting Bugs
Even though NovOS is in an **Early Pre-Alpha** state, tracking bugs is essential.
- Check the issue tracker to ensure the bug hasn't already been reported.
- Provide step-by-step instructions to reproduce the issue in QEMU.
- Include the exact commit hash and Rust compiler version you are using.

### 2. Suggesting Enhancements
We welcome architectural discussions through RFCs (Request for Comments).
- Please submit an issue tagged as `enhancement` or open a PR in the `novos-rfcs` directory before writing major code changes.
- Ensure any UI/UX suggestions align with the NovOS Design Language (NDL).

### 3. Pull Requests
- **Branch Naming**: `feature/your-feature`, `bugfix/issue-number`, or `refactor/what-you-changed`.
- **Code Style**: We use `rustfmt`. Ensure your code matches standard Rust formatting.
- **No Standard Library**: Remember that NovOS is `#![no_std]`. You cannot use `std::`. We rely heavily on `alloc::` and `core::`.
- **Compile Check**: Always run `cargo check` and test in QEMU via `.\tools\legacy\run.ps1` before opening a PR.

## Development Environment Setup

1. Install the Rust nightly toolchain:
   ```bash
   rustup default nightly
   rustup component add rust-src llvm-tools-preview
   ```
2. Install QEMU for your platform.
3. On Windows, use the provided `build.ps1` and `run.ps1` in `tools/legacy/`.

## Architectural Guidelines

- **No Premature Optimization:** Prefer clean, readable code over heavily optimized unsafe blocks unless profiling demands it.
- **Living Objects:** State is managed via versioned objects in `src/objects/`. Do not default to writing traditional flat files.
- **Permanent APIs:** Any struct exposed to the `novui` component layer must use a robust Builder pattern (see `novui/components/`).

By contributing, you agree to adhere to our [Code of Conduct](CODE_OF_CONDUCT.md).
