# ADR 0001: Why Rust?

## Status
Accepted

## Context
NovOS is a bare-metal desktop operating system intended for automotive enthusiasts and power users. Operating systems have historically been written in C or C++, which provide low-level control but suffer from widespread memory safety vulnerabilities (e.g., buffer overflows, use-after-free). We needed a systems programming language that offers performance on par with C/C++ but guarantees memory safety to ensure the stability and security of the platform.

## Decision
We chose **Rust** as the primary language for the NovOS kernel and userland platform.

## Consequences
- **Pros:**
  - Guaranteed memory safety at compile-time via the borrow checker, preventing an entire class of common OS vulnerabilities.
  - Zero-cost abstractions enable high-level programming constructs without runtime overhead.
  - Excellent built-in tooling (Cargo) simplifies dependency management, testing, and building compared to traditional Makefiles and CMake scripts.
  - Strong, modern type system prevents many logic errors at compile time.
- **Cons:**
  - Steeper learning curve for developers accustomed to C/C++.
  - Dealing with bare-metal hardware often requires `unsafe` blocks, which must be carefully audited.
  - Longer compile times, especially as the monolithic kernel grows.

## Alternatives Considered
- **C/C++**: Rejected due to the cognitive overhead required to manage memory safely and the long history of security vulnerabilities in C-based operating systems.
- **Zig**: A strong contender for its simplicity and excellent C interoperability, but its ecosystem and memory safety guarantees (which rely on runtime checks rather than compile-time guarantees) are not as mature as Rust's.
