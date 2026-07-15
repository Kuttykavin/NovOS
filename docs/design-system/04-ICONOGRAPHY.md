# 4. Iconography

## Purpose
To replace generic desktop metaphors (floppy disks for "save", magnifying glasses for "search") with concrete, instantly recognizable automotive metaphors. The iconography system grounds the user in the physical reality of the garage.

## Usage Rules
- Icons must be bold, geometric, and clearly legible on small displays or from a distance.
- Do not use abstract metaphors.
  - *Save:* An ECU chip icon or a checkmark, not a floppy disk.
  - *Settings:* A ratchet or a gear, not a slider panel.
  - *Network/Community:* A connected wiring harness, not a globe.
- Icons must always be paired with a text label in the Explorer profile; labels can be hidden in the Builder profile.

## States
- **Default:** Stroke width of 2px, utilizing `color-text-secondary`.
- **Active/Selected:** Stroke width increases to 2.5px, color shifts to `color-primary`, and the icon may fill (solid instead of outline).
- **Disabled:** Stroke width 2px, `color-text-disabled`.

## Variants
- **Dashboard Widgets:** Large, highly detailed illustrative icons.
- **Action Bar / Toolbars:** 24x24px strict grid, simplified outlines.
- **Diagnostic Icons:** Industry-standard ISO automotive symbols (e.g., the universal "Check Engine" engine block outline) must be used for all physical car warnings to prevent confusion.

## Spacing
- Icons inside buttons must maintain `space-sm` (8px) distance from the accompanying text.
- Standalone icons require a minimum touch target hitbox of 44x44px, regardless of the visual size of the icon itself.

## Motion
Icons feature micro-animations on interaction:
- A "Refresh" icon mimics a spinning gear.
- A "Connect" icon shows a plug physically sliding into a socket.
- These animations play once per interaction using `motion-duration-fast`.

## Accessibility
All SVG icons must contain `<title>` and `<desc>` tags for screen readers. The high-contrast Track Mode thickens all icon strokes by 1px globally.

## Future Scalability
The icon library is built as an SVG sprite sheet via NovPack. Third-party developers can hook into the standard library to ensure their apps look native, or they can submit new automotive icons to the central NovOS repository for OS-wide use.
