# 14. Package Store

## Why does this exist?
The current state of installing automotive software involves downloading sketchy `.exe` files from 15-year-old forum threads, turning off Windows Defender, and hoping it isn't malware. The Package Store exists to bring secure, one-click, standardized software management to the automotive world via `NovPack`.

## How does it improve the automotive journey?
It guarantees safety and compatibility. Because NovOS uses a unified SDK for hardware communication, a user knows that any tool downloaded from the Package Store will instantly work with their USB/CAN adapter. There is no hunting for drivers.

## How does it connect with the rest of NovOS?
The Package Store is the frontend for `NovPack`. Installed applications are placed into the system **Toolbox** and made searchable via **Nova**. The store also manages updates for third-party **Widgets** used on the **Dashboard**.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** The storefront highlights educational apps, simple code scanners, and vehicle management tools.
- **Enthusiast:** Highlights datalogging software, track timers, and community apps.
- **Builder:** Highlights raw hexadecimal editors, CAN sniffers, and standalone ECU management software.

## User Goals & Workflow
- **Goal:** Safely discover and install automotive software.
- **Workflow:** Open Package Store -> Search "CAN Analyzer" -> Click Install -> App is instantly available in the Toolbox.

## Navigation & Interactions
- App pages focus heavily on hardware compatibility (e.g., clearly stating "Requires OBD2 K-Line Adapter").
- One-click rollback functionality if an update breaks a critical tuning workflow.

## Component Hierarchy & IA
```text
PackageManagerUI (Root)
├── NovPackBackend (Handles the actual installation/sandboxing)
├── StorefrontRenderer (UI)
└── UpdateDaemon (Background service)
```

## Mermaid Diagram
```mermaid
graph TD
    User[User clicks Install] --> UI[PackageManagerUI]
    UI --> Backend[NovPackBackend]
    
    Backend --> Verify[Verify Signature]
    Verify -- Pass --> Sandbox[Allocate Sandbox]
    
    Sandbox --> Install[Install to Toolbox]
    Install --> Nova[Index in SearchManager]
    Install --> Dash[Add Shortcut to Dashboard]
```

## Future Expansion
- **Hardware Bundling:** Purchasing physical hardware (like a NovOS-branded OBD2 dongle) automatically injects the necessary software licenses into the user's Package Store account.
