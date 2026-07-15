# 17. Accessibility

## Purpose
Accessibility in NovOS is not just about accommodating disabilities; it is about ensuring the system is usable in extreme physical environments (glaring sun, high-vibration race tracks, wearing thick mechanic gloves). "Situational disability" is the default state of the automotive user.

## Usage Rules
- **Contrast is Non-Negotiable:** All text and critical UI elements must pass WCAG AAA contrast ratios.
- **Hitbox Sizing:** The minimum touch target size is `48x48px` globally, regardless of the visual size of the icon inside it.
- **Redundancy:** Never rely on a single sensory channel. If an error occurs, the UI must show a red color, display a warning icon, write a text explanation, and optionally trigger a hardware chime.

## States
- **Standard Mode:** High contrast dark mode tailored for garage use.
- **Track Mode:** An extreme accessibility state that strips all non-essential UI, maximizes font sizes, and uses pure black/white/red.
- **High-Vibration Mode:** Increases spacing and drag-handle sizes to prevent accidental misclicks when using a tablet mounted in a stiffly sprung race car.

## Variants
- **Color-Blind Palettes:** The OS offers specific global token overrides for Protanopia, Deuteranopia, and Tritanopia, shifting the semantic `color-danger` and `color-safe` tokens to easily distinguishable hues.
- **Screen Reader (NovVoice):** A highly specialized screen reader that understands how to parse live telemetry (e.g., reading out "RPM 4000... 4500... 5000" smoothly rather than stuttering on every single integer change).

## Spacing
Enforced via the Layout Grid. Spacing must never be reduced below `space-sm` (8px) between interactive elements to prevent "fat-finger" errors.

## Motion
- **Reduce Motion:** Users can toggle off all spatial animations. In this state, windows instantly snap rather than sliding, and gauge needles snap to their current value rather than sweeping.

## Future Scalability
Future accessibility features include integrating with physical haptic motors (e.g., vibrating a connected smartwatch or steering wheel when a shift-light threshold is reached).
