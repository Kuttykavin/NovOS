# ADR 0007: NovDesktop Environment

**Date:** 2026-07-08
**Status:** Proposed

## Context
NovOS has successfully implemented the NovUI declarative framework and several core applications (Settings, System Monitor, Terminal). Currently, the system boots into a legacy hardcoded Dashboard (the "instrument cluster" prototype) which acts as the root desktop shell. Applications are launched by typing commands into the Dashboard's terminal prompt.

While functional, allowing the automotive-themed Dashboard to dominate the desktop (90% dashboard, 10% desktop) limits the flexibility of the OS as a daily computing platform. Users expect a traditional, clean desktop environment (wallpaper, launcher, taskbar) where automotive features exist as specialized applications rather than the permanent background.

## Decision
We will implement **M9: NovDesktop**. The goal is not merely to replace the dashboard, but to **introduce NovDesktop as the primary workspace while transforming Garage Dashboard into NovOS's flagship application.**

The architecture will shift to:
`Kernel -> Window Manager -> NovDesktop -> NovUI Applications`

The new NovDesktop will include:
1. **Dynamic NDL Wallpaper Engine**: Premium, animated backgrounds (e.g. Carbon, Midnight) instead of static solid colors.
2. **NovDock**: A custom, floating, center-aligned dock with glassmorphism, subtle magnification, and active indicator underlines.
3. **App Launcher**: A search-first launcher (triggered by the Super key) instead of category menus.
4. **Desktop Widgets**: Clean, optional NDL widgets (Garage Status, Calendar, Fuel Log). Default desktop is clean and icon-free.
5. **Workspaces**: Support for multiple virtual desktops (General, Garage, Development) switchable via keyboard.

The existing "Dashboard" will not be deleted. It will be refactored into a standalone, first-class NovUI application named **"Garage Dashboard"**, allowing users to open the automotive workspace when desired (70% desktop, 30% automotive identity).

## Consequences
- **Positive:** Instantly makes NovOS feel like a mature, cohesive operating system rather than a terminal shell.
- **Positive:** Lowers the barrier to entry by removing the need for CLI commands to open graphical apps.
- **Positive:** Separates the "daily computing" context from the "automotive" context, providing a more balanced UX.
- **Negative:** Requires significant refactoring of `src/ui/mod.rs` to decouple the hardcoded dashboard rendering from the root framebuffer loop.
