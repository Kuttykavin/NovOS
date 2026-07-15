# 12. Developer Platform

## Why does this exist?
Building automotive software today requires developers to spend 80% of their time writing custom drivers for dozens of different USB-to-serial adapters and 20% writing actual logic. The Developer Platform exists to standardize hardware access, allowing developers to write an app once and have it run on any NovOS device perfectly.

## How does it improve the automotive journey?
It sparks a renaissance in automotive software. By lowering the barrier to entry, a single developer can build a beautiful, highly specific application (e.g., a tool dedicated solely to analyzing rotary engine apex seal health) without needing a team of hardware engineers. This provides the end-user with vastly superior tools.

## How does it connect with the rest of NovOS?
The Developer SDK provides hooks into the **Ignition Kernel** (for hardware), the **Automotive Language Engine (ALE)** (for rendering UI based on the user's Profile), and the **Package Store** (for distribution). A developer's app lives natively within the **Window System**, snapping cleanly alongside first-party tools.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- Developers write apps that ask the ALE for the current Profile.
- If the app detects an **Explorer**, it renders a simplified UI with large buttons.
- If the app detects a **Builder**, it automatically exposes advanced hexadecimal configurations. The developer does not have to write two separate apps.

## User Goals & Workflow
- **Goal:** Build and distribute powerful automotive software rapidly.
- **Workflow:** Include NovOS SDK -> Call `Ignition::Telemetry::get(RPM)` -> Compile via NovPack -> Upload to Package Store.

## Navigation & Interactions
- Apps are required to adhere to the Window System's strict tiling rules. (No custom, non-resizable floating windows allowed).
- Security sandboxing ensures no third-party app can brick an ECU without explicit user permission.

## Component Hierarchy & IA
```text
SDKManager (Root)
├── HardwareAbstractionLayer (HAL)
├── ALERouter (UI context engine)
└── SandboxEnforcer (Security layer)
```

## Mermaid Diagram
```mermaid
graph TD
    App[Third-Party App] --> SDK[NovOS SDK]
    
    SDK --> HAL[Hardware Abstraction Layer]
    SDK --> ALE[Automotive Language Engine]
    
    HAL --> Kernel[Ignition Kernel]
    Kernel --> Adapter[Physical USB/CAN Adapter]
    
    ALE --> UI[Window System Renderer]
    UI --> Profile{Check User Profile}
    Profile -- Explorer --> RenderSimple[Draw Simple UI]
    Profile -- Builder --> RenderComplex[Draw Advanced UI]
```

## Future Expansion
- **Hardware Development Kits (HDK):** NovOS-certified physical breakout boards that allow electrical engineers to easily integrate custom sensors (e.g., suspension potentiometers) into the NovOS ecosystem with zero driver configuration.
