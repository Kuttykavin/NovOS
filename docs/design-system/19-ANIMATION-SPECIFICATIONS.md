# 19. Animation Specifications

## Purpose
Animation in NovOS is not decorative; it is the physics engine of the UI. It conveys weight, speed, and state changes. The animation specifications define the exact mathematical curves used to simulate mechanical and physical automotive properties.

## Usage Rules
- Developers must use predefined Motion Tokens, never hardcoded CSS transition values.
- Animations must never exceed 300ms unless they are specifically designed as a long-running loading state.
- Telemetry animations (gauges, graphs) must run on a separate rendering thread to prevent OS-level stutters from affecting data accuracy.

## States & Easing Curves
1. **Mechanical Snap (`ease-mechanical`):**
   - Curve: `cubic-bezier(0.1, 0.9, 0.2, 1)`
   - Use: Window tiling, opening heavy menus, dragging widgets.
   - Feel: Heavy mass quickly accelerated, snapping hard into place.
2. **Relay Click (`ease-relay`):**
   - Curve: `linear`
   - Duration: 50ms
   - Use: Buttons, hardware toggles.
   - Feel: Instantaneous, tactile electronic switch.
3. **Fluid Needle (`ease-fluid`):**
   - Curve: Damped spring physics (mass: 1, stiffness: 100, damping: 15)
   - Use: Analog gauges, progress bars.
   - Feel: A physical needle reacting to torque, slightly overshooting on rapid deceleration.

## Variants
- **Error Shake:** A specialized 3-frame horizontal translation (-5px, +5px, -5px) used on inputs when invalid data is entered.
- **Connection Scan:** A slow, linear gradient sweep used over Vehicle Components to indicate active data transfer.

## Spacing
Animations must strictly respect the Layout Grid. A window scaling up must originate from the center of its assigned grid cells and expand outward until it hits the gutter boundaries.

## Accessibility
All animations must hook into the global `prefers-reduced-motion` system setting. When active, all `ease-mechanical` and `ease-fluid` curves are overridden to instant state changes or 100ms crossfades.

## Future Scalability
The animation engine will eventually support 3D Z-axis physics, allowing for subtle parallax effects on 3D vehicle wireframes to provide depth perception without requiring VR/AR hardware.
