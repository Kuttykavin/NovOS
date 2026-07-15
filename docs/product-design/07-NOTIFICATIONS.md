# 7. Notifications

## Why does this exist?
Standard notifications (like an email ping) are dangerous distractions in an automotive context. If a user is datalogging a car at 120mph on a track, a software update popup could obscure a critical oil pressure drop. The Notification system exists to enforce strict, safety-first priority routing.

## How does it improve the automotive journey?
It filters the noise. By understanding the vehicle's state, NovOS knows when the user is driving or tuning. It suppresses trivial alerts and only allows catastrophic vehicle warnings (Critical DTCs, sensor thresholds) to break through, utilizing full-screen, high-contrast flashing overlays to ensure the driver sees the danger.

## How does it connect with the rest of NovOS?
The Notification system (`AlertManager`) listens to the **Ignition Kernel** for raw telemetry thresholds and DTCs. It connects with **NOV AI** to offer instant diagnostic help when a warning is dismissed. It also powers the "Track Mode" toggle in **Settings**.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** An alert says, "Your engine is running hot. Please pull over safely," accompanied by a large NOV AI button for help.
- **Enthusiast:** "Coolant Temp Exceeded 230F."
- **Builder:** "ECT > 230F. Ignition Timing Retard active (-4 deg)."

## User Goals & Workflow
- **Goal:** Never miss a critical engine event, and never be distracted by a trivial OS event.
- **Workflow:** Event occurs -> PriorityEngine evaluates -> If driving/tuning, suppress all but CRITICAL -> Display full-screen red warning.

## Navigation & Interactions
- **Critical Alerts:** Full screen, requiring a massive, deliberate swipe to dismiss (designed for gloved hands).
- **Notification Drawer:** Swipe down from the top bar to see suppressed/historical alerts.

## Component Hierarchy & IA
```text
AlertManager (Root)
├── EventListener (Kernel/App hooks)
├── PriorityEngine (Checks against DND/Track Mode state)
└── UIOverlayManager (Draws alerts above the WindowManager)
```

## Mermaid Diagram
```mermaid
stateDiagram-v2
    [*] --> Listening
    
    Listening --> EventReceived: Knock Detected
    EventReceived --> PriorityEngine
    
    state PriorityEngine {
        CheckType --> CheckContext
        CheckContext --> Action
    }
    
    Action --> RenderOverlay: "WARNING: ENGINE KNOCK"
    RenderOverlay --> NOVAi: User clicks "Diagnose"
```

## Future Expansion
- **Custom Triggers:** Allowing users to write simple logic gates (e.g., `IF Boost > 15psi AND AFR > 13.0 THEN Trigger Critical Alert`).
