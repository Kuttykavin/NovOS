# 1. Desktop Experience (The Dashboard)

## Why does this exist?
The static desktop of folders and shortcuts was designed for office workers organizing documents. The NovOS Dashboard exists because the automotive world is live, dynamic, and physical. When you are connected to a car, you need to see its heartbeat immediately.

## How does it improve the automotive journey?
It eliminates the "launch phase." In traditional computing, you boot the PC, then double-click the tuning software, then load the vehicle profile. The Dashboard skips this entirely. When NovOS boots while plugged into an OBD2 port, the Dashboard instantly populates with the telemetry, maintenance schedules, and active projects for that specific vehicle.

## How does it connect with the rest of NovOS?
The Dashboard is not a separate application; it is the visual surface of the `VehicleContextManager`. 
- It pulls data streams from the **Garage** (to know which car is active).
- It runs **Widgets** (powered by the ALE).
- It provides a persistent Action Bar to invoke **Nova** (Search) and **NOV AI**.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** The Dashboard is clean, showing simple "Vehicle Health" checks (OK/Warning) and educational widgets (e.g., "Learn about your brakes").
- **Enthusiast:** The Dashboard shifts focus to project management. Widgets display upcoming track days, parts delivery tracking, and community feed updates.
- **Builder:** The Dashboard maximizes data density. It runs raw CAN bus sniffers, multi-axis telemetry graphs, and instant-access hexadecimal editors.

## User Goals & Workflow
- **Goal:** Immediate contextual awareness of the connected vehicle.
- **Workflow:** Boot OS -> ALE detects Vehicle -> Dashboard renders live widgets. No manual intervention required.

## Navigation & Interactions
- Swipe/Scroll between custom pages (e.g., "Telemetry Page" vs. "Build Page").
- Tap a widget to expand it seamlessly into the **Window System**.

## Component Hierarchy & IA
```text
DashboardManager (Root)
├── ContextEngine (Pulls Active Vehicle)
├── GridManager (Widget layouts)
└── GlobalActionBar (Persistent across OS)
```

## Mermaid Diagram
```mermaid
graph TD
    Kernel[Ignition Kernel] --> OBD2[OBD2 Connection]
    OBD2 --> ALE[Auto Language Engine]
    ALE --> Profile{User Profile}
    
    Profile -- Explorer --> Clean[Render Simple Health Dashboard]
    Profile -- Enthusiast --> Project[Render Project & Parts Dashboard]
    Profile -- Builder --> Raw[Render Raw Telemetry Dashboard]
```

## Future Expansion
- **AR Dashboard Integration:** Outputting the Dashboard interface directly into a vehicle's Heads-Up Display (HUD) via the OBD2/CAN link.
