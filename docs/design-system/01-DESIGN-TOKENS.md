# 1. Design Tokens

## Purpose
Design Tokens form the atomic foundation of the NovOS Design Language (NDL). They abstract raw values (hex codes, pixel measurements) into semantic variables (e.g., `color-danger`, `space-lg`). This ensures consistency across the OS and allows the Automotive Language Engine (ALE) to scale UI density dynamically based on the user's Experience Profile.

## Usage Rules
- Developers must NEVER hardcode pixel values or hex codes in UI components.
- Tokens must be used for all margins, paddings, colors, and typography sizes.
- Tokens automatically scale: `space-md` on an Explorer profile might resolve to `16px`, but on a Builder profile (which requires high density), it resolves to `8px`.

## States
Tokens themselves do not have interaction states, but they define them:
- `color-action-default`
- `color-action-hover`
- `color-action-active` (Hardware pressed state)
- `color-action-disabled`

## Variants
- **Density Variants:** `compact` (Builder), `standard` (Enthusiast), `comfortable` (Explorer).
- **Environment Variants:** `day-mode` (glaring sun), `night-mode` (dark cabin), `track-mode` (maximum contrast).

## Spacing
Spacing tokens use a 4px baseline grid to ensure mathematical harmony.
- `space-xs`: 4px
- `space-sm`: 8px
- `space-md`: 16px (Default glove-friendly padding)
- `space-lg`: 24px
- `space-xl`: 32px

## Motion
Motion tokens define the duration and easing of animations, ensuring they mimic physical automotive components.
- `motion-duration-fast`: 100ms (Electronic switch)
- `motion-duration-base`: 250ms (Analog needle sweep)
- `motion-easing-mechanical`: `cubic-bezier(0.4, 0.0, 0.2, 1)` (Mimics mechanical resistance)

## Accessibility
Tokens enforce minimum contrast ratios. If a developer uses `color-text-primary` over `color-bg-base`, the token system guarantees a WCAG AAA contrast ratio. High-contrast environment tokens automatically override standard tokens when "Track Mode" is engaged.

## Future Scalability
The token architecture is built to support theming engines. In the future, a user could download a "1990s JDM" theme from the Marketplace, which simply overrides the base NDL tokens with neon greens and amber oranges without breaking the UI layout.
