# 4. Navigator

## Why does this exist?
The traditional File Explorer (`C:\Users\Name\Documents`) forces users to translate their physical projects into abstract data trees. The Navigator exists because a mechanic doesn't think in terms of "directories and extensions"; they think in terms of "Vehicles, Tunes, and Logs."

## How does it improve the automotive journey?
It eliminates manual file management. When you download a `.bin` ECU file, you don't save it to a "Downloads" folder and drag it to a "Miata" folder. The Navigator intercepts it, reads the metadata, sees it is for a Miata, and places it in the "ECU Maps" pillar of the Miata's Garage space automatically.

## How does it connect with the rest of NovOS?
The Navigator is the data visualization layer for the **Garage**. It works hand-in-hand with the **Automotive Language Engine (ALE)**, which renders data intelligently (e.g., rendering a `.csv` log file as a mini line-graph thumbnail instead of a generic document icon). 

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Abstract file extensions are completely hidden. They see "Car Manual" and "Maintenance Receipt."
- **Enthusiast:** Sees chronological project versions (e.g., "Suspension Build V1", "Suspension Build V2").
- **Builder:** Can toggle "Raw View" to see exact byte sizes, raw hex headers, and direct file paths for legacy script compatibility.

## User Goals & Workflow
- **Goal:** Browse automotive assets without thinking about computer file systems.
- **Workflow:** Open Navigator -> See "My Vehicles" -> Click "S14 Silvia" -> Click "Telemetry Logs" -> See visual sparkline previews of all track day logs.

## Navigation & Interactions
- **Pillar Navigation:** Column-based browsing (Vehicle -> Category -> Asset) which is highly intuitive for touch scrolling.
- **Auto-Sorting:** Dragging any file onto a Vehicle automatically categorizes it (Log, Tune, Part, Manual).

## Component Hierarchy & IA
```text
DataManager (Root)
├── AssetParser (ALE - creates visual thumbnails based on data)
└── ColumnRenderer
    ├── VehicleColumn (Garages)
    ├── CategoryColumn (Tunes, Logs, Parts)
    └── AssetColumn (The files themselves)
```

## Mermaid Diagram
```mermaid
graph LR
    Nav[Navigator] --> V1[Vehicle: Tacoma]
    Nav --> V2[Vehicle: BRZ]
    
    V2 --> Maps[ECU Tunes]
    V2 --> Logs[Datalogs]
    
    Logs --> Log1[.csv (Rendered as Sparkline Thumbnail)]
    Maps --> Map1[.bin (Rendered as 3D VE Table Thumbnail)]
```

## Future Expansion
- **Native Git for Tunes:** Behind the scenes, the Navigator will use version control for ECU maps, allowing a user to visually "rewind" to a tune from last Tuesday if the current one is causing misfires.
