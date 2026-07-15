# 9. Buttons

## Purpose
Buttons in NovOS are the primary actuators of the system. They represent the digital equivalent of a physical toggle switch, ignition button, or mechanical relay. They must communicate certainty and safety, especially when triggering destructive actions (like flashing an ECU).

## Usage Rules
- **Size Matters:** Any button used on a primary Dashboard or during an active tuning session must have a minimum height of 48px to accommodate touch usage in moving vehicles.
- **Confirmation:** Buttons triggering critical hardware actions MUST utilize a "hold-to-confirm" or "slide-to-confirm" mechanism rather than a simple click to prevent accidental actuation.
- **Labels:** Button labels must use action verbs ("Flash ECU", "Clear DTCs", "Publish Build"). Never use vague labels like "Submit."

## States
- **Resting:** Solid background, high contrast text.
- **Hover:** Lightness +10%.
- **Active (Pressed):** The button physically "depresses" (scales down to 98% and loses border highlight) to provide immediate tactile visual feedback.
- **Disabled:** 30% opacity, ignoring all pointer events. A tooltip should explain *why* it is disabled (e.g., "Ignition must be ON to flash").

## Variants
- **Primary:** `color-primary` background. Used for the single most important action on a screen.
- **Secondary:** Transparent background, `color-border-default` outline. Used for alternative actions.
- **Danger:** `color-danger` background. Reserved exclusively for destructive actions (Wiping memory, formatting storage).
- **Toggle:** A switch styled like a physical hardware toggle (e.g., a covered safety switch for "Track Mode").

## Spacing
- **Internal Padding:** `space-md` (16px) horizontal, `space-sm` (8px) vertical.
- **Group Spacing:** Adjacent buttons must be separated by at least `space-sm` (8px) to prevent misclicks.

## Motion
Buttons utilize the "Relay Click" motion easing (`motion-easing-mechanical`, 50ms). The visual response to a click must be instantaneous.

## Accessibility
Buttons must support full keyboard focus, highlighted by a thick 2px outline. ARIA labels are required if the button only contains an icon (e.g., a "gear" icon must have `aria-label="Settings"`).

## Future Scalability
Buttons are mapped to the hardware layer. A developer can easily bind a physical steering wheel button via CAN bus to actuate any digital UI Button in NovOS.
