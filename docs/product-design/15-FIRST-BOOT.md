# 15. First Boot (OOBE)

## Why does this exist?
First impressions matter. If NovOS booted to a generic desktop with a recycling bin and a file explorer, the user would immediately assume it's just a reskinned Linux distro. The First Boot sequence exists to aggressively establish the new automotive paradigm from the very first second the screen turns on.

## How does it improve the automotive journey?
It eliminates the blank canvas problem. Instead of dropping the user into an empty desktop and expecting them to figure out how to use the OS, the First Boot sequence actively guides them to connect their car, define their skill level, and populate their Garage. Within 5 minutes, the OS is fully functional and providing live data.

## How does it connect with the rest of NovOS?
The First Boot is the initialization routine for the entire system. 
- It configures the **Automotive Language Engine (ALE)** by asking for the Experience Profile.
- It populates the **Garage** by asking the user to connect their car.
- It launches the **Dashboard** as the grand finale of the setup process.

## How does it adapt for Explorer, Enthusiast, and Builder users?
The core purpose of the First Boot is *making* this choice. The OS explicitly tells the user: "This choice does not lock features. It only changes how NovOS speaks to you." This ensures beginners aren't intimidated, and professionals aren't frustrated by condescending tutorials.

## User Goals & Workflow
- **Goal:** Transition from a blank device to a live, vehicle-connected dashboard in under 5 minutes.
- **Workflow:** Boot Animation -> Select Profile -> Connect OBD2 (Auto-detect vehicle) -> Transition to live Dashboard.

## Navigation & Interactions
- Linear wizard. No skipping the "Add Vehicle" step; a vehicle must be added (even manually) to initialize the OS properly.
- The UI uses fluid, hardware-inspired animations (gauge sweeps, relays clicking) rather than generic loading spinners.

## Component Hierarchy & IA
```text
OnboardingManager (Root)
├── ProfileSelector (Sets ALE state)
├── VehicleDetector (Invokes HAL to scan OBD2/CAN)
└── HandoffController (Passes state to DashboardManager)
```

## Mermaid Diagram
```mermaid
stateDiagram-v2
    [*] --> HardwareBoot
    HardwareBoot --> GaugeSweepAnimation
    GaugeSweepAnimation --> ProfileSelect: "Who are you?"
    
    ProfileSelect --> GarageInit: "Let's connect your car."
    
    state GarageInit {
        Wait[Waiting for OBD2 connection...] --> Detected[Vehicle Detected: Miata]
        Detected --> PullSpecs[Pulling OEM Specs from Cloud]
    }
    
    GarageInit --> LaunchDashboard: "Ignition Ready."
    LaunchDashboard --> [*]
```

## Future Expansion
- **Cloud Profile Restore:** A user buys a new NovOS tablet, logs in during First Boot, and their entire Garage, tuning files, and custom Dashboard layouts are instantly synced from the cloud.
