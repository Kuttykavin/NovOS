# 18. Responsive Behavior

## Purpose
NovOS must run flawlessly on a 5-inch embedded dashboard screen, a 10-inch rugged mechanic's tablet, and a 34-inch ultrawide monitor in a dyno cell. The responsive system must ensure UI density scales intelligently without breaking the Layout Grid.

## Usage Rules
- **No Horizontal Scrolling:** Except for specific timeline/graph elements, core UI panels must never require horizontal scrolling. They must wrap or collapse into the grid.
- **Column Scaling:** The grid scales from 4 columns (mobile/dash) to 8 columns (tablet) to 12+ columns (desktop).
- **Profile Overrides:** The ALE can force a denser layout on a smaller screen if the user is a "Builder", overriding standard responsive breakpoints.

## States
- **Compact (0px - 600px):** Single-column focus. The Window System disables split-screen and forces full-screen apps only.
- **Standard (601px - 1024px):** Tablet mode. 50/50 split-screen enabled. Global Action bar moves to the bottom.
- **Expanded (1025px+):** Desktop mode. Multi-way split-screen enabled. Global Action bar moves to the left side.

## Variants
- **Widgets:** A 2x2 widget on a tablet might automatically reflow into a 4x1 sparkline on an ultrawide monitor to utilize the horizontal space better.

## Spacing
Gutters and margins scale proportionally. A 24px margin on Desktop becomes a 12px margin on a Dash screen to preserve screen real estate for data.

## Motion
When the screen resizes (e.g., docking a tablet into a monitor), the Window System smoothly transitions the grid state, animating windows into their new tiled positions rather than instantly snapping, helping the user maintain spatial awareness of their tools.

## Accessibility
Regardless of the screen size, text must never scale below the minimum legible size (12px/14px). If a widget becomes too small to display its text on a 5-inch screen, it must gracefully degrade into a single Icon or sparkline.

## Future Scalability
The responsive system is being built to support irregular aspect ratios (like the ultra-wide, short displays often used for digital rear-view mirrors or custom dashboard gauge clusters).
