# Changelog

All notable changes to NovOS will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased] - 2026

### Added (M15 - NovUI 2.0)
- **NovUI Layout Strategy Engine:** Replaced manual layout engines with `LayoutStrategy`, fully supporting `LayoutState` (Loading, Empty, Offline) and unified `LayoutTransition`.
- **Builder Pattern Components:** Implemented strict Builder APIs for all components (e.g., `ButtonBuilder`, `CardBuilder`, `GaugeBuilder`) ensuring production-quality type safety.
- **Automotive Native Components:** Added first-class components tailored to the garage (`VehicleCard`, `GarageCard`, `TelemetryGraph`, `RPMIndicator`, `DiagnosticBadge`, `TimelineBuilder`).
- **Showcase Application:** Added a new `nov.showcase` app to demonstrate and validate all NovUI components in the bare-metal kernel environment.

### Changed
- Refactored `DockStrategy` to use a data-driven approach, binding directly to an application registry rather than relying on manual widget inserts.
- Updated `DashboardStrategy` to utilize generic zones rather than hard-coded layouts, allowing for infinite scalability (Race Timer, Climate, Media, etc.).
- Reorganized `ndl/` (NovOS Design Language) with dedicated token engines (`theme`, `grid`, `elevation`, `motion`).

### Removed
- Legacy hardcoded UI color constants in `ndl/mod.rs` have been marked for deprecation in favor of the new Theme engine.

---
*(Note: M1-M14 history has been omitted for brevity as the project was in a private research state).*
