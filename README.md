# NovOS
**The Open-Source Automotive Operating System**

> *Everything is alive. Nothing truly dies.*

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](https://opensource.org/licenses/MIT)
[![Status: Pre-Alpha](https://img.shields.io/badge/Status-Pre--Alpha-red.svg)]()
[![Language: Rust](https://img.shields.io/badge/Language-Rust-orange.svg)]()

NovOS is a bare-metal, completely from-scratch operating system written in Rust, designed exclusively for the automotive ecosystem. 

Unlike traditional operating systems built for documents and web browsers, NovOS is built for living vehicles, real-time diagnostics, and the garage environment. It natively integrates OBD-II diagnostic protocols, capability-based security, versioned object state, and the NOV voice assistant into the core kernel structure.

> **Status: Early Pre-Alpha**  
> NovOS is currently in an early development phase. The core kernel, bootloader, memory allocator, and initial UI are functional. However, it is **not yet ready** for daily driving or real-world automotive deployments.

---

## 🏎️ Core Features

- **Automotive Native:** Real ELM327 OBD-II protocol layer built into the kernel, with a virtual fallback for emulator testing.
- **Living Objects:** A capability-based, version-tracked object store instead of traditional flat files.
- **NovUI 2.0:** A from-scratch, data-driven, Rust-based GUI framework (`novui/`) featuring high-fidelity gauges, telemetry graphs, and dashboard layouts.
- **Garage Persistence:** Full ATA disk driver with VFS snapshotting ensuring vehicles, diagnostics, and configurations persist across reboots.
- **Intelligence Built-in:** The NOV voice assistant subsystem and keyword engine are foundational layers, not afterthoughts.
- **Memory Safe:** Built in 100% stable/nightly Rust, leveraging strict type safety to prevent standard C-style memory exploits in kernel space.

## 🏗️ Architecture Overview

NovOS follows a modular, monolithic kernel design. The dependency direction is strictly:  
`Kernel -> Services -> NDL (Design Language) -> NovUI -> Applications`. 

For a complete breakdown of the source tree, see the [Project Structure](PROJECT_STRUCTURE.md).

## 🚀 Getting Started

### Prerequisites
- [Rust (Nightly)](https://rustup.rs) (Required for `#![no_std]` and custom target features)
- [QEMU](https://www.qemu.org/download/) (Required for emulation)

### Build & Run
We currently provide PowerShell scripts for building and launching the OS on Windows. 

```powershell
# Navigate to the project root
cd novos

# Compile the kernel and prepare the ISO
.\tools\legacy\build.ps1

# Launch in QEMU with a persistent ATA virtual disk
.\tools\legacy\run.ps1
```

*(Note: Unix support via Make/Bash is actively on the roadmap for macOS and Linux contributors).*

## 🗺️ Roadmap
We have successfully completed Milestone 15 (NovUI 2.0). We are actively working towards M16 (Advanced Desktop & Layout rendering). 

For the complete project history and future plans, check out the [ROADMAP.md](ROADMAP.md) and [CHANGELOG.md](CHANGELOG.md).

## 🤝 Contributing
NovOS is an open-source project and we welcome contributions from the community! Whether you are a Rust systems engineer, a UX designer, or a car enthusiast, there is a place for you.

Please read our [Contributing Guidelines](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md) before submitting pull requests.

## 🛡️ Security
If you discover a security vulnerability within NovOS, please review our [Security Policy](SECURITY.md) for responsible disclosure. Do not open public issues for zero-day vulnerabilities.

## 📜 License
This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## 🙏 Acknowledgements
Built by the NovOS team and the open-source Rust OSDev community. 
Inspired by the builders, mechanics, and drivers who push the limits of what's possible in the garage.
