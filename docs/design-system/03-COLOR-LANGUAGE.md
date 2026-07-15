# 3. Color Language

## Purpose
Color in NovOS is functional, not decorative. Because the OS operates physical machinery, color conveys safety and vehicle state. Misusing color (e.g., using red for a generic "Cancel" button) dilutes its meaning and can cause a driver to ignore a critical engine alert.

## Usage Rules
- **Red (`color-danger`):** STRICTLY reserved for catastrophic vehicle failures (Knock, Overheating, Oil Starvation) and destructive OS actions (Wiping an ECU).
- **Yellow/Amber (`color-warning`):** Reserved for non-catastrophic vehicle alerts (Check Engine Light, Low Fuel).
- **Green (`color-safe`):** Reserved for successful hardware connections and optimal operating temperatures.
- **Brand/Action (`color-primary`):** A high-visibility, synthetic blue/purple used for primary OS buttons (e.g., "Flash Tune", "Open Garage").
- **Backgrounds (`color-bg-*`):** Strictly dark-mode by default. Pure black (`#000000`) is utilized extensively to save battery on OLED screens and reduce cabin glare at night.

## States
Colors shift luminance based on interaction:
- **Hover:** +10% lightness.
- **Active (Pressed):** -10% lightness, simulating physical compression.
- **Disabled:** Desaturated to 0% and set to 30% opacity.

## Variants
The OS utilizes a "Track Mode" color variant that forces maximum contrast. In Track Mode, subtle grays are eliminated, and only stark black, white, and primary alert colors are rendered to ensure instant glanceability at 150mph.

## Spacing
(Color does not dictate spacing, but color boundaries must respect the Layout Grid tokens to prevent visual bleeding).

## Motion
- **Critical Alerts (Red):** Pulse using a hard, rapid easing curve to simulate a physical warning strobe.
- **Safe States (Green):** Fade in smoothly, communicating stability.

## Accessibility
Color is never the *only* indicator of state. A critical alert must be Red, but it must also be accompanied by a warning icon (Iconography) and bold text (Typography) to accommodate color-blind users (Protanopia/Deuteranopia).

## Future Scalability
The semantic color mapping allows the ALE to completely recolor the OS without breaking safety rules. If a user installs a "Ferrari Red" theme, the OS intelligently shifts the semantic `color-danger` to a flashing strobe pattern so it still stands out against the red UI.
