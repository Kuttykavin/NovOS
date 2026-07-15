# 11. Workshop

## Why does this exist?
The Garage is designed for an individual owner with a few cars. A professional mechanic or tuning shop handles dozens of cars a week. The Workshop exists to provide enterprise-grade fleet management, data locking, and invoice generation without losing the core automotive focus of the OS.

## How does it improve the automotive journey?
For professionals, time is money. Instead of manually writing down VIN numbers, customer complaints, and diagnostic codes across three different pieces of software, the Workshop automates the entire intake process. Plugging the NovOS tablet into a customer car instantly generates a profile, logs the codes, and starts a repair ticket.

## How does it connect with the rest of NovOS?
The Workshop is an overarching wrapper around the **Garage**. It utilizes the **Window System's** multi-workspace capabilities to allow a mechanic to monitor "Bay 1" and "Bay 2" simultaneously. It connects to the **Marketplace** to allow shops to sell their locked tunes.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer / Enthusiast:** This feature is entirely hidden to keep the OS clean and simple.
- **Builder:** This feature is unlocked, transforming the UI from a personal garage into a high-density, multi-vehicle command center.

## User Goals & Workflow
- **Goal:** Maximize shop throughput and securely manage customer data.
- **Workflow:** Customer arrives -> Plug in NovOS -> Auto-generate Customer Garage -> Run Scan -> Click "Generate PDF Report" -> OS outputs a professional invoice with attached telemetry.

## Navigation & Interactions
- **Fleet Dashboard:** Replaces the standard single-car Dashboard with a grid view of all cars currently in the shop.
- **Data Locking:** Builders can cryptographically lock `.bin` files they create, preventing the customer from altering or copying the tune.

## Component Hierarchy & IA
```text
FleetManager (Root)
├── CustomerDatabase (Multi-tenant wrapper for Garage)
├── ReportGenerator (PDF compiler)
└── SecurityEnforcer (Handles tune locking/encryption)
```

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant Mechanic
    participant Workshop
    participant Car
    
    Mechanic->>Workshop: Plug into new car
    Workshop->>Car: Pull VIN via OBD2
    Car-->>Workshop: VIN: 1HGCM...
    Workshop->>Workshop: Create "Customer: John Doe" Garage
    Workshop->>Car: Pull DTCs
    Car-->>Workshop: P0420
    Workshop->>Mechanic: Display "P0420 - Catalytic Converter"
    Mechanic->>Workshop: Click "Generate Intake Report"
    Workshop->>Mechanic: PDF created and saved to Customer Garage
```

## Future Expansion
- **Parts Distributor API:** Direct integration with wholesale parts suppliers, allowing a mechanic to order the necessary replacement parts directly from the Workshop interface based on the pulled diagnostic codes.
