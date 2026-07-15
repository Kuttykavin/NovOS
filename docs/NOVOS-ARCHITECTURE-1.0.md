# NovOS Architecture 1.0

This document serves as the single source of truth for the NovOS platform architecture, freezing the foundational systems design as of the NovOS 1.0 (M9) milestone.

---

## 1. The Boot Sequence

When NovOS boots on bare metal (or a virtual machine), the initialization flows from hardware to userspace in strict layers:

1. **Bootloader (GRUB/Multiboot2):** Loads the kernel ELF into memory, sets up early page tables (via `boot.s`), and jumps into `kernel_main`.
2. **Ignition Kernel (`ik::boot`):** The foundational layer initializes the memory allocator, preemptive scheduler, CPU interrupts, and low-level drivers (Serial, VGA). It prepares the CPU for multitasking.
3. **System Services:** The VFS (Virtual File System) and NCL (NovOS Communication Layer) mount the environment and load user configurations.
4. **Window Manager (`wm::init`):** Claims the framebuffer and prepares the compositor to draw multiple overlapping surfaces.
5. **NovDesktop Environment:** The Desktop Manager takes control, drawing the background, rendering the NovDock, and waiting for user input.
6. **Interactive Loop:** The system enters a `hlt` loop, waking on hardware interrupts (timer ticks, keyboard/mouse input) to preemptively schedule tasks and redraw the UI.

---

## 2. Ignition Kernel (IK)

The **Ignition Kernel** is the foundational micro-layer of NovOS. 

- **Role:** It breathes life into the bare metal hardware. It is responsible solely for low-level mechanics: memory allocation, scheduling, process switching, page tables (`vmem`), and interrupts.
- **Philosophy:** The Ignition Kernel is entirely unaware of graphical user interfaces, desktops, or advanced network stacks. It exposes a clean, boring internal API (`ik::memory`, `ik::scheduler`, `ik::process`) to higher-level systems.
- **Security:** It enforces ring-based execution and a capability matrix (`ik::capability`) to secure system resources.

---

## 3. NovDesktop Environment

**NovDesktop** is the operating environment that users interact with. It transitions NovOS from a raw shell into a spatial, multi-window graphical desktop.

- **Desktop Manager:** Owns the lowest graphical layer, painting the wallpaper and desktop widgets.
- **Desktop Composition Engine (DCE):** A rendering subsystem dedicated to compositing visual effects like blur, drop shadows, and window transparency without tangling with window logic.
- **Widgets:** A system for pinning glanceable information (like a Clock or Garage Status) directly to the desktop surface.

---

## 4. NovDock & Nova

Navigation and application launching are centralized through two primary UI elements:

- **NovDock:** A visually rich, animated dock anchored to the edge of the screen. It displays running applications, pinned favorites, and system status indicators. 
- **Nova:** The omni-directional command palette. Pressing a global hotkey invokes Nova over the current screen. Nova is the gateway to the system—acting as an app launcher, a search engine, and an entry point for NOV AI commands.

---

## 5. NovUI Framework

**NovUI** is the declarative UI toolkit used to build applications within NovOS.

- **Architecture:** It relies on a unidirectional data flow (State -> View -> Render). Developers define interfaces declaratively, and NovUI efficiently calculates layouts and renders them to the window's backing buffer.
- **Components:** It provides standard UI controls (buttons, text fields, lists, containers) that adhere to the system's design language.
- **NDL (NovOS Design Language):** NovUI strictly enforces NDL, guaranteeing that all applications—whether system or third-party—share the same sleek, automotive-inspired identity, complete with glassmorphism, accent colors, and consistent typography.

---

## 6. Workspaces

NovDesktop supports isolated **Workspaces** (Virtual Desktops).

- **Function:** The Window Manager tracks windows in segmented lists. Only windows belonging to the "active" workspace are rendered to the screen.
- **Routing:** Mouse and keyboard inputs are routed only to the visible windows of the active workspace.
- **Experience:** Users can fluidly swipe or hotkey between workspaces, keeping tasks separated (e.g., Development vs. Diagnostics).

---

## 7. Notification Framework

The **Notification Framework** is an OS-level service responsible for routing transient alerts to the user.

- **Decoupled Delivery:** Applications do not draw their own popups. Instead, they send a message to the NotificationService (`platform::notify`).
- **Rendering:** The Desktop Manager composites notifications as toast overlays on top of all other windows.
- **Scalability:** By centralizing notifications, NovOS ensures consistent styling, prevents spam through rate-limiting, and can suppress alerts during focus modes (e.g., Driving Mode).

---

## Internal Naming Conventions

While the public identity of NovOS is distinct and branded (e.g., *Ignition Kernel*, *NovDesktop*, *Nova*), internal codebase naming remains simple, descriptive, and strictly functional (e.g., `WindowManager`, `InputManager`, `Renderer`). This ensures long-term maintainability as the platform scales toward Phase C (The User Platform).
