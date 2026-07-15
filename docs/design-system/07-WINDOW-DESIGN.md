# 7. Window Design

## Purpose
The Window Design in NovOS rejects the traditional desktop metaphor (title bars with X buttons, drop shadows, overlapping layers). Windows are designed as solid, structural "panels" that tile together perfectly. They exist to hold tools and data without getting in the way of the physical work.

## Usage Rules
- **No Overlapping:** Windows cannot float on top of one another.
- **No Close Buttons (X):** To prevent accidental closures by gloved hands, windows are closed by swiping them off the screen edge or using a dedicated large "Close Tool" button within the app itself.
- **Thick Borders:** The borders between split-screen windows must be thick enough to grab blindly.

## States
- **Focused (Active):** The active window is highlighted by a subtle `color-primary` border (2px).
- **Unfocused (Inactive):** The border reverts to `color-border-default`. Note: Even unfocused windows continue to render telemetry at full framerate.
- **Dragging:** The window shrinks slightly (95% scale) and becomes slightly transparent to indicate it is detached from the grid.

## Variants
- **Fullscreen:** The default state for single applications.
- **Split-Screen:** 50/50, 70/30, or 4-way grid, automatically handled by the WindowManager.
- **Overlay (Nova/AI):** The only exception to the overlapping rule. These are blurred, transient panels that disappear the moment they lose focus.

## Spacing
- **Drag Handle (Splitter):** 16px minimum width between tiled windows.
- **Window Padding:** `space-md` (16px) inside the window before content begins.

## Motion
- **Snapping:** When a dragged window gets within 30px of an edge, it aggressively snaps into the layout grid.
- **Swapping:** Dragging Window A over Window B causes them to crossfade and swap positions.

## Accessibility
Window borders and splitters must pass a 3:1 contrast ratio against the background. Drag handles feature a high-contrast pill icon in the center to clearly indicate they are interactive.

## Future Scalability
The window rendering architecture (handled by the ALE) separates the content from the container. In the future, this allows the OS to project the content of a window directly onto an external display (like a VR headset or an automotive HUD) without needing to render the window borders at all.
