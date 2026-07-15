# 11. Navigation

## Purpose
Navigation in NovOS must be hyper-efficient. It abandons the traditional "Start Menu -> All Programs -> Category -> App" hierarchy. Navigation is flat, driven by the Active Vehicle context, and heavily reliant on global search (Nova).

## Usage Rules
- **No Deep Nesting:** The user should never be more than two clicks away from their data.
- **Context is King:** Navigation elements (like Breadcrumbs) must always display the active vehicle (e.g., `Garage > S14 > Tunes`).
- **Global Action Bar:** A persistent, non-scrollable bar must always be visible on screen to provide immediate escape routes (Home, Search, AI).

## States
- **Active Route:** Highlighted in `color-primary`.
- **Inactive Route:** Muted `color-text-secondary`.

## Variants
- **Global Action Bar:** The master navigation, containing the Dashboard (Home) button, Nova trigger, Garage selector, and Settings.
- **Workspace Pager:** A horizontal carousel indicator at the top of the Window System showing which split-screen setup is active.
- **Navigator Pillars:** The column-based navigation used when browsing files, ensuring the user can always see the parent folder structure.

## Spacing
The Global Action Bar is fixed at 64px height on touch devices and 48px on non-touch devices, providing massive hit targets for the most critical OS functions.

## Motion
- **Page Transitions:** Navigating between root sections (e.g., from Dashboard to Garage) uses a rapid, flat crossfade. No sweeping spatial transitions that cause motion sickness.
- **Workspace Swiping:** A 1:1 physical drag feeling. The screen moves exactly with the user's three-finger swipe.

## Accessibility
All navigation elements must be fully traversable via the `Tab` key. The Global Action Bar must remain anchored to the bottom (or side, based on user preference) so screen magnifier users always know where it is.

## Future Scalability
The Action Bar is modular. Third-party developers cannot permanently add icons to it (to prevent bloat), but the user can "pin" a specific macro (e.g., "Start Datalog") directly to the Action Bar for instant access.
