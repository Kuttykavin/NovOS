# User Journey & Interaction Architecture

This document maps the core user journey in NovOS, from the initial interaction to daily use. It uses text-based layouts, Information Architecture (IA) diagrams, and component trees to define the experience without prematurely locking into a visual style.

## 1. Information Architecture (IA)

Unlike a traditional OS file system (`C:\Users\Name\Documents`), NovOS structures data around the physical reality of the user's automotive life.

```mermaid
graph TD
    Root[NovOS Core] --> Garage[The Garage]
    Root --> Toolbox[The Toolbox]
    Root --> Network[The Network]
    
    Garage --> VehicleA[Vehicle: 1999 Mazda Miata]
    Garage --> VehicleB[Vehicle: 2021 Ford F-150]
    
    VehicleA --> BuildLog[Build Log & Timeline]
    VehicleA --> Telemetry[Telemetry & Logs]
    VehicleA --> ECU[ECU Maps]
    VehicleA --> Specs[Manuals & Specs]
    
    Toolbox --> Diagnostics[Diagnostics App]
    Toolbox --> Tuner[Tuner Studio]
    Toolbox --> Parts[Parts Catalog]
    
    Network --> Community[Community Builds]
    Network --> Marketplace[Marketplace]
```

## 2. The First Boot (OOBE) Workflow

The Out of Box Experience is designed to immediately establish NovOS as a specialized automotive tool.

```mermaid
stateDiagram-v2
    [*] --> Welcome
    Welcome --> Connect: "Establish Ignition (Network/Power)"
    Connect --> ProfileSelect
    
    state ProfileSelect {
        [*] --> Explorer
        [*] --> Enthusiast
        [*] --> Builder
    }
    
    ProfileSelect --> VehicleSetup: "Park your first vehicle in the Garage"
    VehicleSetup --> ConnectOBD2: (Optional) Plug into car
    VehicleSetup --> ManualEntry: (Optional) Enter VIN/Make
    
    ConnectOBD2 --> Dashboard
    ManualEntry --> Dashboard
    Dashboard --> [*]
```

## 3. The Adaptive Dashboard (Daily Use)

The Dashboard replaces the traditional desktop. Its component tree dynamically updates based on the active Vehicle and the user's Experience Profile.

### Dashboard Component Tree

```text
Dashboard (Root)
│
├── Header Panel
│   ├── Active Vehicle Selector
│   ├── Connection Status (OBD2 / CAN / Offline)
│   └── Profile Toggle (Explorer / Enthusiast / Builder)
│
├── Main Viewport (Widget Grid)
│   ├── [Widget: Live Telemetry Gauge]
│   ├── [Widget: Next Maintenance Task]
│   └── [Widget: Quick Access Tools]
│
└── Action Bar (Bottom/Side)
    ├── Open Toolbox (App Drawer)
    ├── Open Garage (Vehicle Manager)
    └── NOV AI Assistant
```

### Profile-Based UI Adaptations (Text Layouts)

#### The Explorer Dashboard Layout
```text
+--------------------------------------------------+
| [Vehicle: 2015 Honda Civic]     [Status: Parked] |
+--------------------------------------------------+
|                                                  |
|  VEHICLE HEALTH              LEARNING CENTER     |
|  [ OK ] No engine codes      - How to check oil  |
|  [ !! ] Tire pressure low    - What is OBD2?     |
|                                                  |
|  MY GARAGE                                       |
|  + Add a modification                            |
|  + Log a fuel fill-up                            |
|                                                  |
+--------------------------------------------------+
```

#### The Builder Dashboard Layout
```text
+--------------------------------------------------+
| [Vehicle: 1999 Miata Turbo]  [Status: CAN LIVE]  |
+--------------------------------------------------+
| RAW TELEMETRY               ACTIVE MAP           |
| RPM: 3450   | IAT: 85F      [VE Table: Rev 4]    |
| MAP: 102kPa | AFR: 14.7     [Ignition: Rev 2]    |
| TPS: 12%    | OILP: 45psi                        |
|                                                  |
| RECENT LOGS                 QUICK TOOLS          |
| - log_trackday_session1.csv [Open Hex Editor]    |
| - log_dyno_pull3.csv        [Open CAN Sniffer]   |
+--------------------------------------------------+
```

## 4. Interaction Diagram: Diagnosing an Error

How NovOS handles a standard task (reading a Check Engine Light) compared to a traditional OS running generic software.

```mermaid
sequenceDiagram
    participant Car as Vehicle (ECU)
    participant OS as NovOS
    participant ALE as Auto Language Engine
    participant User as User
    
    Car->>OS: Broadcasts DTC P0300 (Random Misfire)
    OS->>ALE: Process Error Code
    
    alt User is Explorer
        ALE->>User: "Your engine is misfiring. Here is a video explaining spark plugs."
    else User is Enthusiast
        ALE->>User: "DTC P0300 detected. Likely causes: Coils, Plugs, Injectors for this engine model."
    else User is Builder
        ALE->>User: "P0300. Cylinder 3 isolated. Show live ignition timing log?"
    end
    
    User->>OS: Click to open Diagnostic Tool
    OS->>Car: Request freeze frame data
```
