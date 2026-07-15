# 13. Vehicle Components

## Purpose
Vehicles are the anchor objects of NovOS. Vehicle components are the visual representations of these physical machines within the UI. They must instantly convey the specific make, model, and active state of the car, rather than relying on generic text labels.

## Usage Rules
- **No Generic Icons:** Never represent a vehicle with a generic "car" silhouette unless the OS completely fails to identify the hardware.
- **Accurate Representation:** When a user connects an OBD2 dongle to a 2015 Honda Civic, the OS must fetch the Civic component rendering (either a wireframe or solid model) from the NovOS cloud repository.
- **State Reflection:** If the active vehicle has a critical engine alert, the vehicle component itself must glow `color-danger`.

## States
- **Idle/Offline:** Rendered in `color-text-secondary`, subtle opacity.
- **Connected (Ignition ON):** Rendered in high-contrast `color-text-primary`.
- **Diagnostic/Error:** The specific part of the vehicle component (e.g., the engine bay of the wireframe) pulses `color-danger`.

## Variants
- **Dashboard Thumbnail:** A 2D silhouette or badge logo, used in the Global Action Bar to indicate the active context.
- **Garage Hero Image:** A large 3D wireframe or high-fidelity render dominating the top of the Garage page.
- **Exploded View:** Used during diagnostics. The vehicle component separates into layers (Chassis, Powertrain, Electrical) to help the user locate a specific sensor.

## Spacing
Vehicle hero components must be allowed to bleed into the margins of the container to simulate physical size, rather than being trapped inside a tight bounding box.

## Motion
- **Connection:** When OBD2 establishes a link, a "scanline" animation sweeps across the vehicle component from front bumper to rear.
- **Exploded View:** Parts smoothly translate away from the center axis (`motion-easing-mechanical`), avoiding erratic spinning.

## Accessibility
Color is not the only indicator of a diagnostic state on a vehicle component. A pulsing, high-contrast target reticle also appears over the affected area, ensuring color-blind users can pinpoint the issue.

## Future Scalability
As augmented reality (AR) matures, these 3D vehicle components will be exportable directly to AR glasses, allowing a mechanic to overlay the NovOS wireframe directly onto the physical car in their bay to locate hidden wiring harnesses.
