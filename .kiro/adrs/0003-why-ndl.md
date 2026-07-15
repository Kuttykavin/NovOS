# ADR 0003: Why NovOS Design Language (NDL)?

## Status
Accepted

## Context
A modern desktop operating system requires a windowing system and a UI toolkit. Most OS ecosystems allow applications to draw whatever they want to their framebuffers or use third-party toolkits (like Qt or GTK), leading to fragmented, inconsistent user experiences. For NovOS, which is positioned as a premium product with a strong automotive identity, visual consistency is critical.

## Decision
We mandate the **NovOS Design Language (NDL)** as the exclusive UI toolkit for all first-party and third-party applications. Apps do not get raw framebuffer access; they must construct their UIs using NDL components.

## Consequences
- **Pros:**
  - **Absolute Consistency:** Every app looks and feels like it belongs in NovOS. Spacing, typography, and colors are universally harmonious.
  - **Theming:** Because the OS controls the drawing of all components, a system-wide theme change (e.g., from Cyan to Orange) instantly applies to all running applications without the apps needing to implement theming themselves.
  - **Simplicity:** Developers do not need to ship heavy UI toolkits with their apps, reducing memory footprint and binary size.
- **Cons:**
  - **Restrictive:** Developers cannot create completely custom, unconstrained UIs (e.g., heavily stylized games or custom canvas elements) easily unless the platform explicitly provides an escape hatch.
  - **Platform Maintenance:** The core OS team bears the burden of building and maintaining a comprehensive suite of UI components that cover all developer needs.

## Alternatives Considered
- **HTML/CSS/WebViews:** Rejected because embedding a browser engine in a bare-metal, resource-constrained OS is prohibitively expensive and goes against our goal of a lightweight, highly-responsive system.
- **Raw Framebuffer Access:** Rejected because it inevitably leads to UI fragmentation and a chaotic user experience.
