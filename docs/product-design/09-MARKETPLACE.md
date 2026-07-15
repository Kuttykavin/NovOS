# 9. Marketplace

## Why does this exist?
The automotive aftermarket is a multi-billion dollar industry plagued by sketchy file-sharing forums, unverified ECU basemaps, and scattered 3D printing repositories. The Marketplace exists to create a verified, native digital economy built directly into the operating system.

## How does it improve the automotive journey?
If a user installs a turbocharger, they cannot start the car on the stock ECU map. In a traditional workflow, they must scour forums for days hoping to find a base map, risking catastrophic engine failure if the file is malicious or incorrect. In NovOS, they open the Marketplace, filter for "Verified Tunes" for their exact engine, purchase it, and flash it instantly with zero risk of malware.

## How does it connect with the rest of NovOS?
The Marketplace is fed contextual data by the **Garage** (so it only shows parts that fit the active vehicle). Purchases are automatically routed to the correct pillar in the **Navigator** (e.g., a `.bin` goes to ECU Tunes, an `.stl` goes to Parts). Software purchases are managed by the **Package Store** backend (NovPack).

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Sees highly-rated, safe cosmetic mods, 3D printable cup holders, and beginner tutorials.
- **Enthusiast:** Sees verified base maps, telemetry dashboard themes, and suspension setup guides.
- **Builder:** Sells their own custom ECU maps or buys highly specialized, raw hexadecimal definition files for obscure ECUs.

## User Goals & Workflow
- **Goal:** Safely acquire digital automotive assets that are guaranteed to work with their hardware.
- **Workflow:** Open Marketplace -> System auto-filters for active Vehicle -> User buys Tune -> Tune automatically appears in Navigator's "ECU Maps" pillar.

## Navigation & Interactions
- Native integration. No web browsers required.
- **One-Click Install:** Buying a tune doesn't just download a file; it stages the file in the flashing tool automatically.

## Component Hierarchy & IA
```text
CommerceManager (Root)
├── ProductCatalog
│   └── FilterEngine (Links to VehicleContextManager)
├── TransactionEngine (NovOS Wallet)
└── AssetDeliverySystem (Routes to Navigator/PackageStore)
```

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant User
    participant Market
    participant Garage
    participant Navigator
    
    User->>Market: Open Marketplace
    Market->>Garage: Request active vehicle ID
    Garage-->>Market: "1993 Mazda RX-7"
    Market->>User: Display RX-7 specific Tunes & Parts
    User->>Market: Buy "Verified Idle Map"
    Market->>Navigator: Store .bin in RX-7/Tunes
    Navigator-->>User: "Ready to flash"
```

## Future Expansion
- **Physical Parts Linkage:** Connecting digital telemetry to physical purchases (e.g., NovOS detects your brake pads are worn via sensor data and suggests a high-performance replacement in the Marketplace).
