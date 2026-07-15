# 5. Motion System

## Purpose
The NovOS Motion System exists to provide physical weight and mechanical feedback to digital interactions. Traditional OS motion often feels floaty, "bouncy," or purely cosmetic. NovOS motion is designed to feel like engaging a clutch, clicking a heavy relay, or watching a physical tachometer needle.

## Usage Rules
- **No Extraneous Animation:** Do not animate elements simply to look "cool." Motion must communicate state changes (e.g., a window snapping into place) or data velocity (e.g., how fast a value is rising).
- **Physical Resistance:** UI elements should resist being dragged and snap forcefully into place, simulating physical mass.
- **Immediate Response:** Input feedback (like a button press) must happen in `< 16ms`. Zero latency is critical for automotive safety tools.

## States
- **Resting:** No motion. Telemetry numbers use hardware-accelerated static rendering.
- **Engaging (Input):** A rapid, linear animation (like a solenoid firing).
- **Settling (Output):** A decelerating curve (like a physical needle coming to rest against a pin).

## Variants
- **Telemetry Motion:** High-hertz, highly damped motion. A digital RPM gauge needle does not "smooth" excessively; it accurately reflects the raw engine data with minimal interpolation.
- **Structural Motion:** Moving windows or expanding widgets. Uses a heavier mass in the physics engine.

## Spacing
Motion paths are strictly linear or grid-aligned. Elements do not arc or float diagonally unless mimicking a specific physical gauge layout.

## Motion Specs (Easing)
- **Mechanical Snap:** `cubic-bezier(0.1, 0.9, 0.2, 1)` - Fast start, heavy deceleration. Used for window tiling.
- **Relay Click:** `cubic-bezier(0.0, 0.0, 1.0, 1.0)` (Linear, 50ms) - Immediate, sharp response. Used for hardware toggles.
- **Fluid Telemetry:** Spring-based physics system tied to the Ignition Kernel's update rate to prevent visual tearing.

## Accessibility
- **Reduce Motion Toggle:** Placed prominently in Settings. When active, all structural motion is reduced to instantaneous state changes or simple crossfades. Telemetry gauges remain active but disable any cosmetic needle "bounce."

## Future Scalability
The motion system is driven by a central physics engine in the Window System. Future third-party apps can simply call `NovUI.Motion.applyMass(element, 10kg)` to instantly get native, heavy-feeling drag-and-drop physics without writing custom animation curves.
