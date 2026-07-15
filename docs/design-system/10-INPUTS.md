# 10. Inputs

## Purpose
Inputs in NovOS capture data from the user. However, standard text fields are often insufficient for automotive use. Inputs in NovOS must cater to hexadecimal entry, rapid numeric adjustment on a dyno, and dirty touchscreens.

## Usage Rules
- **Contextual Keyboards:** When a user clicks a numeric input (like a VE table cell), the OS must present a massive, touch-friendly Numpad overlay, not a full QWERTY keyboard.
- **Hardware Fallback:** All inputs must support manipulation via physical hardware (e.g., using PageUp/PageDown on a keyboard to increment/decrement a selected cell by a specific step value).
- **Validation First:** Never allow a user to input a value that exceeds the physical safety limits of the hardware without throwing an immediate alert.

## States
- **Resting:** Flat background, bottom border only (a clean, technical aesthetic).
- **Focused:** The bottom border thickens and changes to `color-primary`. A blinking block cursor (not a thin line cursor) appears for maximum visibility.
- **Error:** The border changes to `color-danger` and shakes violently (`motion-error-shake`) to alert the user of an invalid input.

## Variants
- **Hex Editor Cell:** Extremely compact, monospaced only, accepts 0-F.
- **Numeric Slider:** A hybrid input that allows typing a number OR dragging a large slider handle left/right. Ideal for touchscreen tuning.
- **Standard Text Field:** Used primarily in the Garage (e.g., entering a vehicle VIN or typing a search query in Nova).

## Spacing
Inputs require a minimum height of 40px (except in high-density Builder hex tables, where they collapse to 24px but expand on focus).

## Motion
- **Slider Drag:** Uses fluid motion tied directly to the user's finger or mouse velocity.
- **Error State:** A rapid 3-frame horizontal shake.

## Accessibility
Inputs must always have visible labels; placeholder text cannot be used as a substitute for a label. Error messages must appear in plain text below the input, never just relying on a red border.

## Future Scalability
Inputs are designed to support mathematical expressions natively. A user can type `+15%` into a fuel cell, and the OS will calculate and apply the absolute value automatically.
