# 3. Nova (System Search & Command)

## Why does this exist?
Traditional start menus require navigating abstract hierarchical folders. Nova exists to collapse the distance between human thought and system action. In a fast-paced workshop or on a dyno, a user needs to execute commands or find data *instantly* via muscle memory.

## How does it improve the automotive journey?
If a car throws a "P0300" code, traditional OS workflows require opening a browser, searching Google, clicking a forum, and reading. With Nova, the user types "P0300" and immediately sees the specific wiring diagram for *their* active vehicle, the definition of the code, and a one-click button to clear it from the ECU.

## How does it connect with the rest of NovOS?
Nova is the central nervous system. It indexes the **Garage** (for local manuals and logs), queries the **Marketplace** (for parts), commands the **Window System** (to launch tools), and hands off complex natural language queries directly to **NOV AI**.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Typing "oil" surfaces step-by-step beginner guides from the Learning Center.
- **Enthusiast:** Typing "oil" surfaces their vehicle's specific maintenance log and oil viscosity specs.
- **Builder:** Typing "oil" instantly highlights the live Oil Pressure telemetry PID and offers to open the datalogger.

## User Goals & Workflow
- **Goal:** Execute commands and find context-aware data globally.
- **Workflow:** Press hotkey -> Overlay appears -> Type "Clear DTCs" -> Hit Enter -> Kernel executes OBD2 clear command.

## Navigation & Interactions
- Blurred overlay that does not disrupt the active Workspace.
- Entirely keyboard operable, but fully touch-responsive with large hitboxes.

## Component Hierarchy & IA
```text
SearchManager (Root)
├── ContextEngine (Filters results by Active Vehicle)
├── LocalIndexer (Builds, Logs, Tools)
├── CommandExecutor (Kernel hooks)
└── UIRenderer
```

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant User
    participant Nova
    participant Garage
    participant Kernel
    
    User->>Nova: Type "Flash Base Map"
    Nova->>Garage: Verify Active Vehicle has "Base Map.bin"
    Garage-->>Nova: Confirmed
    Nova->>User: Action: [Execute Flash via CAN]
    User->>Nova: Click Execute
    Nova->>Kernel: Initiate secure bootloader sequence
```

## Future Expansion
- **Voice Context:** Allowing mechanics to shout "Nova, record log" from underneath the chassis, utilizing acoustic noise-canceling tuned specifically for loud exhaust frequencies.
