# 6. Settings

## Why does this exist?
General-purpose operating systems bury hardware protocol configuration deep in Device Manager or terminal commands. NovOS Settings exists because interacting with serial ports, CAN bus networks, and K-Line adapters is a primary, daily function of the automotive user.

## How does it improve the automotive journey?
It pulls complex hardware configuration to the surface. If a user needs to change a CAN baud rate to talk to a standalone Haltech ECU, they don't need to open a command line and type `ip link set can0 type can bitrate 500000`. They open Settings and flip a beautiful, physical-looking toggle switch.

## How does it connect with the rest of NovOS?
Settings dictates how the **Ignition Kernel** talks to the outside world. It also houses the master switch for the **Automotive Experience Profile** (Explorer/Enthusiast/Builder), which instantly reconfigures the **Automotive Language Engine (ALE)** globally.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** The hardware page simply says "OBD2 Connected" with a green checkmark.
- **Enthusiast:** Sees basic Bluetooth/Wi-Fi OBD dongle settings and connection stability metrics.
- **Builder:** Unlocks the "Raw Hardware" view, allowing manual setting of CAN termination resistors, baud rates, and bit-timing logic.

## User Goals & Workflow
- **Goal:** Effortlessly bridge the digital OS with the physical vehicle hardware.
- **Workflow:** Plug in USB adapter -> Settings auto-detects -> User confirms protocol (e.g., ISO 15765-4) -> Kernel establishes link.

## Navigation & Interactions
- Hardware-first navigation. Network and Display settings are secondary to Vehicle Communication ports.
- Physical-style toggle switches that provide immediate visual feedback of state.

## Component Hierarchy & IA
```text
ConfigurationManager (Root)
├── HardwareController (Binds to Ignition Kernel)
├── ProfileController (Triggers ALE updates)
└── SystemUpdater (Binds to NovPack)
```

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant User
    participant Settings
    participant Kernel
    participant ALE
    
    User->>Settings: Set Profile to "Builder"
    Settings->>ALE: Broadcast Global Profile Change
    ALE-->>User: OS UI instantly increases data density
    
    User->>Settings: Set CAN0 to 1Mbps
    Settings->>Kernel: ioctl(CAN0, 1000000)
    Kernel-->>Settings: Link Up
    Settings-->>User: Green Status Indicator
```

## Future Expansion
- **Cloud Hardware Sync:** A mechanic's specific CAN adapter configurations and port mappings are saved to the cloud, allowing them to log into any NovOS tablet in the shop and have their hardware work instantly.
