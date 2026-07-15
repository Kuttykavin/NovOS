# 2. Typography

## Purpose
Typography in NovOS is engineered for data density and extreme legibility. Unlike a word processor, NovOS displays rapidly fluctuating numbers (RPM, AFR, Temperatures). The typography system must prevent "jitter" and ensure a mechanic can read a diagnostic code from six feet away.

## Usage Rules
- **Monospaced Numbers:** All numeric data streams MUST use tabular (monospaced) figures so that characters do not shift horizontally when values change.
- **Hierarchy:** Strict adherence to semantic headers (`H1` for active vehicle, `H2` for primary widgets, `Body` for logs).
- **Avoid Italics:** Italics reduce legibility on low-resolution shop tablets and are strictly forbidden for telemetry data.

## States
- **Static Text:** Standard rendering.
- **Live Telemetry Text:** Rendered with hardware-accelerated anti-aliasing to prevent tearing during high-hertz updates.
- **Warning Text:** Pulses gently (using `motion-duration-slow`) to attract attention without blinding the user.

## Variants
- **Display Typeface (e.g., NovOS Sans):** Used for large headers, dashboard titles, and First Boot screens. Clean, geometric, and authoritative.
- **Data Typeface (e.g., NovOS Mono):** Used for all hex editors, datalogs, and telemetry gauges. Engineered with slashed zeroes and distinct 1s, Is, and Ls.

## Spacing
Line height (leading) is highly constrained in the Builder profile to maximize data density, but expanded in the Explorer profile for easier reading of educational material.
- `font-line-height-data`: 1.2
- `font-line-height-reading`: 1.5

## Motion
Typography rarely moves. When it does (e.g., a number ticking over), it uses a rolling animation (like a physical odometer) rather than instantly flashing a new character, which helps the human eye track the rate of change.

## Accessibility
- **Minimum Size:** No font smaller than 12px (14px on touchscreens) is permitted.
- **Weight:** Medium (500) is the default body weight; Regular (400) is considered too thin for glaring environments.

## Future Scalability
The font rendering engine is abstracted so that custom fonts (purchased via the Marketplace to match a specific car's physical gauge cluster) can be swapped in globally via the `ConfigurationManager`.
