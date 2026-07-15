# 8. Widgets

## Why does this exist?
Opening a dedicated application just to check a single parameter (like Battery Voltage) is inefficient. Widgets exist to surface live, continuous data directly onto the Dashboard, turning the OS itself into a customizable gauge cluster.

## How does it improve the automotive journey?
It provides passive, glanceable peace of mind. A user can leave NovOS running on a mounted tablet in their project car, and the widgets will serve as a digital dashboard—showing boost pressure, GPS speed, and temperatures—without ever needing to launch a heavy piece of tuning software.

## How does it connect with the rest of NovOS?
Widgets are the building blocks of the **Dashboard**. They are supplied by the **Marketplace** (third-party devs can sell custom gauges), and they pull their live data directly from the **Ignition Kernel** via the `WidgetEngine` broker.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Widgets are educational or task-based (e.g., a widget showing a progress bar to the next oil change).
- **Enthusiast:** Widgets are lifestyle-focused (e.g., a Community Feed widget, a lap-timer widget).
- **Builder:** Widgets are purely data-driven (e.g., raw CAN hexadecimal sniffers, multi-axis sparklines).

## User Goals & Workflow
- **Goal:** Build a personalized, live-updating dashboard for the connected car.
- **Workflow:** Long-press Dashboard -> Add Widget -> Select "Analog Tachometer" -> Bind to "OBD2 RPM" -> Widget animates to life.

## Navigation & Interactions
- Drag-and-drop grid snapping.
- **Smart Resizing:** Dragging a widget's corner doesn't just make it bigger; it changes its rendering mode (e.g., a 1x1 widget is a number, a 2x2 is a gauge, a 4x2 is a historical line graph).

## Component Hierarchy & IA
```text
WidgetEngine (Root)
├── GridManager (Dashboard layout controller)
├── DataBroker (Pub/Sub system for telemetry)
└── WidgetSandbox (Secure rendering for 3rd-party widgets)
```

## Mermaid Diagram
```mermaid
graph TD
    Kernel[Ignition Kernel] -- "RPM: 3500" --> Broker[DataBroker]
    
    Broker --> Widget1[Widget: Simple Number]
    Broker --> Widget2[Widget: Analog Needle]
    Broker --> Widget3[Widget: Line Graph]
    
    Widget1 --> Render[Update UI]
    Widget2 --> Render
    Widget3 --> Render
```

## Future Expansion
- **IoT Integration:** Widgets that control physical garage hardware (e.g., a button widget that triggers a relay to turn on exhaust extraction fans in the physical workshop).
