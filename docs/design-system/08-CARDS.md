# 8. Cards

## Purpose
Cards are the primary structural container within applications and the Dashboard. They group related information (e.g., a specific vehicle in the Garage, a block of telemetry, a tuning parameter). Cards are the physical "gauges" of the digital dashboard.

## Usage Rules
- Cards must contain only one primary subject or dataset. Do not mix unrelated data (e.g., Engine Temp and Wi-Fi status) in a single card.
- Cards must have clear, high-contrast borders. NovOS does not use drop shadows to indicate elevation, as shadows reduce contrast in glaring environments.
- Cards are the base element for all Dashboard Widgets.

## States
- **Resting:** Standard flat border (`color-border-subtle`).
- **Interactive (Hover):** Border changes to `color-border-active`.
- **Alert State:** If a card contains telemetry that exceeds a threshold, the entire card border flashes `color-danger`.
- **Selected:** The card is filled with a low-opacity `color-primary` wash.

## Variants
- **Data Card:** Dense, minimal padding. Used for hexadecimal tables and telemetry streams.
- **Action Card:** Contains large buttons and icons. Used in the Garage for "Add Vehicle" or in the Marketplace.
- **Status Card:** Small, highly visible cards used to show connection states (e.g., "OBD2 LINK: OK").

## Spacing
- **Internal Padding:** `space-md` (16px) for standard, `space-sm` (8px) for Builder profile density.
- **Corner Radius:** `radius-sm` (4px). NovOS uses sharp, machined edges, not overly rounded bubbly shapes.

## Motion
- **Expansion:** Tapping a Card smoothly expands it to fill the entire window or screen, revealing deeper data (e.g., tapping an RPM card opens a historical RPM graph).

## Accessibility
The entire Card acts as a hit area when appropriate, preventing the user from needing to tap a tiny icon inside the card. Focus states for keyboard navigation apply a high-contrast 2px outline around the card.

## Future Scalability
Cards are designed as isolated WebAssembly/NovRuntime components. A developer can build a custom Card (e.g., a specialized fuel mixture calculator) and users can drag and drop it directly into their own dashboard layouts.
