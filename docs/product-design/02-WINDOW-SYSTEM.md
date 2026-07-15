# 2. Window System

## Why does this exist?
Floating, overlapping windows (like in Windows or macOS) require precise cursor control and assume the user's primary focus is managing the UI. The NovOS Window System exists because mechanics have greasy hands, wear thick gloves, and work on small touchscreens in glaring sunlight where overlapping windows get lost.

## How does it improve the automotive journey?
It guarantees that critical data is never accidentally hidden. If you are tuning a fuel map, you cannot risk the live telemetry window falling behind the tuning window. Strict tiling and split-screen snapping ensure data is always adjacent, legible, and locked in place.

## How does it connect with the rest of NovOS?
The Window System is deeply integrated with the **Dashboard** and **Nova**. When Nova launches a tool, the Window System calculates the current workspace density. If the screen is empty, it launches full screen. If a tool is open, it automatically splits the screen 50/50. 

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Defaults to single, full-screen applications to minimize cognitive load.
- **Enthusiast:** Allows simple 50/50 split screens (e.g., a YouTube tutorial on the left, the Garage manual on the right).
- **Builder:** Unlocks complex grid layouts (e.g., 4-way splits) and multi-monitor workspace paging for dyno tuning setups.

## User Goals & Workflow
- **Goal:** Keep the UI out of the way of the physical work.
- **Workflow:** Launch Tool A -> Fullscreen. Launch Tool B -> Auto-split. Adjust ratio via massive drag handles.

## Navigation & Interactions
- Edge-swiping to cycle through active Workspaces.
- 10px thick drag handles for resizing, engineered for gloved hands.

## Component Hierarchy & IA
```text
WindowManager (Root)
├── InputHandler (Touch/Glove optimized)
└── WorkspaceManager
    ├── FullscreenNode
    └── SplitScreenNode (Enforces no overlap)
```

## Mermaid Diagram
```mermaid
stateDiagram-v2
    [*] --> Workspace1
    
    state Workspace1 {
        [*] --> SingleApp
        SingleApp --> SplitApp: User opens second tool
        SplitApp --> SingleApp: User closes tool
    }
    
    Workspace1 --> Workspace2: Three-finger swipe (Switch to Dyno View)
```

## Future Expansion
- **Hardware-Triggered Snapping:** If the OS detects a wideband O2 sensor connected via serial port, it automatically snaps a wideband gauge to the right edge of the current workspace.
