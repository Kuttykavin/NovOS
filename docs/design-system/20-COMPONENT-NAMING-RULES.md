# 20. Component Naming Rules

## Purpose
To maintain absolute discipline within the codebase and the design system, NovOS strictly enforces "boring" internal naming conventions. While the marketing/product side might call a feature "Nova," the design system and codebase must use highly descriptive, functional names.

## Usage Rules
- **No Branded Names:** Do not use `NovaGauge`, `SynapseButton`, or `IgnitionCard`.
- **PascalCase for Components:** e.g., `TelemetryGaugeWidget`, `GlobalActionBar`.
- **Kebab-case for Tokens/CSS:** e.g., `color-danger`, `motion-easing-mechanical`.
- **Descriptive Prefixes:** Group components by their domain (e.g., `Widget...`, `Nav...`, `Input...`).

## Allowed vs. Forbidden Examples
### System Search (Nova)
- **Forbidden:** `NovaInput`, `NovaOverlay`
- **Allowed:** `SearchManagerInput`, `GlobalSearchOverlay`

### Dashboard
- **Forbidden:** `IgnitionDesktop`, `MainScreen`
- **Allowed:** `DashboardGrid`, `WidgetContainer`

### Artificial Intelligence (NOV AI)
- **Forbidden:** `NovAIChat`, `CoDriverOverlay`
- **Allowed:** `IntelligenceOverlay`, `ConversationalInput`

## Component Hierarchy Mapping
The design system names must map 1:1 to the Rust/WebAssembly struct names in the User Space implementation.
If Figma contains a component called `Widget/AnalogTachometer`, the Rust codebase must contain `struct WidgetAnalogTachometer`.

## Future Scalability
By enforcing strict, descriptive naming conventions now, the design system can scale to thousands of components without developers guessing what `SuperWidgetV2` actually does. When a new developer joins the project, `InputHexadecimalCell` tells them exactly what the component is and how it functions.
