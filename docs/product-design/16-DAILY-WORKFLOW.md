# 16. Daily Workflow

## Why does this exist?
Specifications in a vacuum are meaningless. The Daily Workflow document exists to prove that the 15 preceding specifications fuse together into a singular, unified experience. NovOS is not a collection of apps; it is a single workflow engine.

## How does it improve the automotive journey?
It eliminates context switching. In traditional environments, diagnosing a car involves a scanner tool, a web browser for forums, and a PDF viewer for manuals. In NovOS, the diagnostic tool, the manual, the community, and the AI all live in the exact same context (the active Vehicle), talking to each other instantly.

## How does it connect with the rest of NovOS?
This document demonstrates the orchestration of the **Garage** (context), the **Dashboard** (visibility), the **Window System** (workspace), **Nova** (execution), and **NOV AI** (analysis).

## How does it adapt for Explorer, Enthusiast, and Builder users?
The workflow changes drastically while utilizing the exact same underlying OS architecture.

### The Explorer Workflow (Learning & Maintenance)
1. **Context:** User turns on NovOS. The **Garage** detects their Honda Civic.
2. **Dashboard:** A **Widget** glows yellow: "Maintenance Due: Brake Pads."
3. **Execution:** User clicks the widget. **Nova** instantly opens the step-by-step beginner guide for Civic brake pads.
4. **Assistance:** The user gets stuck on a stubborn bolt. They invoke **NOV AI**, which suggests using a breaker bar or penetrating fluid.
5. **Completion:** User clicks "Done." The **Garage** logs the maintenance, and the **Dashboard** widget turns green.

### The Builder Workflow (Dyno Tuning)
1. **Context:** User connects to a race car via CAN bus.
2. **Workspace:** The **Window System** loads the "Tuning" layout (Hex Editor on left, Telemetry on right).
3. **Execution:** User does a pull on the dyno. They see a dip in torque.
4. **Analysis:** They highlight the dip on the telemetry graph and ask **NOV AI**. AI points out the injector duty cycle is maxed out.
5. **Commerce:** The user hits **Nova**, searches "1000cc injectors," and instantly buys them via the **Marketplace**.

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant User
    participant Dashboard
    participant Nova
    participant Garage
    participant Kernel
    
    Note over User,Kernel: Unified Interaction Model
    User->>Dashboard: Views active vehicle (Garage context)
    Dashboard->>User: Shows Warning Widget
    User->>Nova: Types command to resolve warning
    Nova->>Garage: Pulls vehicle-specific data
    Nova->>Kernel: Executes hardware fix (e.g. clear DTC)
    Kernel-->>Dashboard: Hardware updated, clear warning
```

## Future Expansion
- **Macro Scripting:** Allowing power users to string together actions from different subsystems (e.g., `When OBD2 Connected -> Open Datalogger -> Start Recording -> Split Screen with Map Editor`).
