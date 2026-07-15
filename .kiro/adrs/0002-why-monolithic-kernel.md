# ADR 0002: Why a Monolithic Kernel?

## Status
Accepted

## Context
When designing a new operating system, a fundamental architectural choice is between a microkernel and a monolithic kernel. Microkernels isolate most services (like file systems and drivers) into user-space processes, theoretically increasing stability. Monolithic kernels run all core services in a single, privileged memory space.

## Decision
We chose a **monolithic kernel architecture** for NovOS.

## Consequences
- **Pros:**
  - **Performance:** Monolithic kernels eliminate the overhead of context switching and inter-process communication (IPC) required when passing messages between user-space services in a microkernel.
  - **Simplicity:** For a completely new OS built by a small team, a monolithic design is much easier to bootstrap. Hardware drivers, the VFS, and networking can simply be function calls to other kernel modules rather than complex IPC protocols.
  - **Rust's Safety:** The primary argument against monolithic kernels is that a bug in a driver can crash the entire system. Because NovOS is written in Rust, the compiler prevents the vast majority of memory bugs that cause these crashes, heavily mitigating the traditional risks of a monolithic design.
- **Cons:**
  - If an `unsafe` block in a driver causes a panic, the entire system crashes.
  - Third-party drivers must be compiled into the kernel or loaded as privileged modules, requiring high trust.

## Alternatives Considered
- **Microkernel:** Rejected because the performance overhead and development complexity (especially around IPC design) would significantly slow down achieving a Minimum Viable Product (MVP).
