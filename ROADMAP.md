# NovOS Roadmap

NovOS is built incrementally. We are currently transitioning from a research and foundational stage (M1 - M14) into our structured graphical component stage (M15+).

## Completed Milestones (Foundations)
- **M1 - M2**: Bootloader configuration, VGA text mode, Memory management and heap allocator.
- **M3 - M4**: Hardware Interrupts (IDT, PIC), CPU timer mapping, standard PS/2 keyboard/mouse input.
- **M5 - M7**: VESA Framebuffer graphics initialization, graphical boot animation, core drawing primitives.
- **M8 - M9**: Initial Garage DB structures, parsing the NovOS Bible requirements, initial NOV intelligence stubs.
- **M10 - M12**: VFS implementation with persistent ATA disk driver, RTL8139 Network driver (TCP/HTTP stack).
- **M13 - M14**: ELM327 OBD-II serial driver implementation, ECU simulation engine, Voice command keyword triggers.

## Recently Completed
- **M15: NovUI 2.0 (Component Foundation)**
  - Rebuilt the NovUI layout engine using the Strategy Pattern (`LayoutStrategy`).
  - Phased out hard-coded `View` constructs for fully typed, Builder-pattern APIs (`Grid`, `Panel`, `Card`, `VehicleCard`).
  - Added native `Gauge`, `TelemetryGraph`, and `Timeline` structures.

## Current & Upcoming Milestones
- **M16: The Desktop & Window Manager**
  - Migrating the legacy `ui/desktop.rs` to the new `novui` M15 framework.
  - Adding overlapping window management and z-indexing.
- **M17: Garage App 2.0**
  - Building the full Garage management application using `VehicleCard` and `TimelineBuilder`.
  - Persisting vehicle builds to the ATA disk via VFS.
- **M18: Live Telemetry Dashboard**
  - Building the primary real-time automotive dashboard using `DashboardStrategy`.
  - Bridging the `obd::elm327` driver directly to `Gauge` and `TelemetryGraph` components.
- **M19: Cross-Platform Build System**
  - Implementing `cargo-make` or `Makefile` support to ensure Linux and macOS contributors can easily build and run NovOS without relying on Windows PowerShell scripts.

## Future Horizons
- Real hardware CAN-bus integration.
- True multi-core scheduling.
- Advanced graphics rendering (hardware acceleration).
