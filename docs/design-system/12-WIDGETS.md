# 12. Widgets

## Purpose
Widgets are the visual lifeblood of NovOS. They transform the Dashboard from a static wallpaper into a live gauge cluster. They are heavily engineered to display high-frequency data without causing the UI to stutter.

## Usage Rules
- **Data First, Chrome Second:** Widgets should not have heavy borders, drop shadows, or unnecessary branding. The data is the design.
- **Hardware Acceleration:** All telemetry widgets MUST utilize WebGL or native rendering pipelines to achieve 60fps+ updates.
- **ALE Adaptation:** A widget must query the Automotive Language Engine to know how to render. If the Profile is "Explorer," an RPM widget might just show a green bar. If "Builder," it shows raw numeric values and sparklines.

## States
- **Online:** Actively receiving data from the `DataBroker`.
- **Offline:** The sensor or CAN bus is disconnected. The widget must visually dim and display a clear "No Signal" icon, rather than freezing on the last known value (which is highly dangerous).
- **Threshold Alert:** If the data crosses a safety threshold (e.g., Oil Temp > 250F), the widget pulses `color-danger`.

## Variants
- **1x1 Micro Gauge:** Single number or small icon (e.g., Battery Voltage).
- **2x2 Analog Gauge:** A circular dial with a sweeping needle.
- **4x2 Sparkline:** A scrolling historical graph showing the last 10 seconds of data.
- **Interactive Widget:** A widget with buttons (e.g., A "Fan Override" toggle).

## Spacing
Widgets have zero external margin; they snap flush against the grid gutters. Internal padding is `space-sm` (8px).

## Motion
- **Needle Sweep:** Uses the `motion-easing-mechanical` curve. The needle must feel like it has physical mass and momentum, slightly overshooting and settling on rapid RPM drops.
- **Graph Scrolling:** Smooth, linear translation. No jittering.

## Accessibility
Analog dial widgets must ALWAYS be accompanied by a digital numeric readout in the center. Color cannot be the only indicator of a threshold alert; the widget must also change its shape or display a warning icon.

## Future Scalability
Widgets use a standardized JSON schema for data binding. This allows users to download a completely custom 3D widget from the Marketplace and instantly bind it to any PID (Parameter ID) the Kernel exposes, without the widget developer needing to write custom hardware drivers.
