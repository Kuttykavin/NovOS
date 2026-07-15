# 6. Layout Grid

## Purpose
The NovOS Layout Grid is the structural foundation that ensures extreme legibility and prevents the chaotic overlap of data. Because mechanics often mount tablets on steering wheels or toolboxes, the grid must remain predictable and perfectly aligned to maximize every square millimeter of screen real estate.

## Usage Rules
- **Snap to Grid:** Every component (Widgets, Windows, Cards) must snap to the grid. There is no free-floating placement.
- **Gutters:** Gutters (the space between columns) are fixed, but their size adapts based on the Experience Profile (dense for Builders, loose for Explorers).
- **No Overlap:** Z-index is practically eliminated. Elements live on a flat, 2D plane to ensure no critical telemetry is ever hidden.

## States
The grid itself is invisible but governs the state of all child elements.
- **Edit Mode (Dashboard):** The grid becomes visible (rendered as subtle crosshairs or dashed lines) to assist users in snapping widgets into place.

## Variants
- **12-Column Grid:** Used on horizontal displays (laptops, wide monitors in workshops).
- **8-Column Grid:** Used on portrait/tablet displays (mounted in car cabins).
- **4-Column Grid:** Used in split-screen mode or on small diagnostic handhelds.

## Spacing
- **Base Unit:** 4px.
- **Gutter Width:** 16px (Default).
- **Margin:** 24px (Distance from the physical edge of the screen).

## Motion
When a user resizes a widget, it does not scale freely. It visibly "snaps" from a 2-column width to a 3-column width, accompanied by a mechanical motion easing curve.

## Accessibility
The grid prevents touch targets from becoming too small or sitting too close together. It guarantees a minimum `48x48px` touch target area for any actionable icon, regardless of the visual size of the icon itself.

## Future Scalability
The grid is mathematically derived, meaning it can scale infinitely. If a user connects a 49-inch ultrawide monitor in a dyno cell, the grid dynamically scales to 24 columns, allowing the user to tile 6 simultaneous tuning apps perfectly.
