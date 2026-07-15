# 5. Garage

## Why does this exist?
The concept of "User Profiles" in a traditional OS (e.g., John's Account vs. Jane's Account) fails in the automotive world. The focus of the work is the car, not the human. The Garage exists to act as the true "root" of the NovOS experience. It is the digital anchor for physical vehicles.

## How does it improve the automotive journey?
It provides a single source of truth for a build. Instead of having a spreadsheet for parts, a folder for datalogs, and a notepad file for torque specs, the Garage unifies all of this under a single "Vehicle Object." When you log an oil change in the Garage, it automatically resets the maintenance widget on the Dashboard.

## How does it connect with the rest of NovOS?
The Garage is the context provider for the entire OS. 
- It tells the **Dashboard** which widgets to load.
- It tells **Nova** which service manuals to prioritize in search.
- It provides the physical directory structure for the **Navigator**.
- It formats data to be shared on the **Community Network**.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** The Garage acts as a digital glovebox. It holds the manual, maintenance reminders, and insurance cards.
- **Enthusiast:** The Garage becomes a project tracker. It calculates total build cost, tracks parts waiting to be installed, and logs dyno numbers.
- **Builder:** The Garage manages complex dependencies, such as which version of a tune file corresponds to which specific camshaft installation, ensuring no mismatched flashes occur.

## User Goals & Workflow
- **Goal:** Maintain a pristine, unified record of a vehicle.
- **Workflow:** Add Vehicle -> Plug in OBD2 to auto-pull VIN -> System automatically populates OEM specs and maintenance intervals.

## Navigation & Interactions
- High-visual carousel of owned vehicles.
- Deep-dive tabs for Specs, Maintenance, Build Sheet, and Connected Data.

## Component Hierarchy & IA
```text
VehicleManager (Root)
├── GarageController (UI for selecting vehicle)
└── VehicleContextManager
    └── EventBusNotifier (Broadcasts active vehicle globally)
```

## Mermaid Diagram
```mermaid
graph TD
    User[Selects S14 Silvia in Garage] --> VCM[VehicleContextManager]
    VCM --> EB[EventBus]
    
    EB --> Dash[Dashboard: Load SR20DET Widgets]
    EB --> Nova[Nova: Prioritize S14 Manuals]
    EB --> Nav[Navigator: Point to S14 ECU Maps]
```

## Future Expansion
- **Virtual Dyno:** The Garage will eventually use logged telemetry and the known physical weight of the vehicle to generate highly accurate estimated horsepower graphs without needing a physical dynamometer.
