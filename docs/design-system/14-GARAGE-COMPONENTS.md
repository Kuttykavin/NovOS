# 14. Garage Components

## Purpose
Garage Components are specialized UI blocks designed to handle the logistical side of automotive ownership—tracking builds, logging maintenance, and managing physical parts. They bridge the gap between digital data and physical grease.

## Usage Rules
- **Timeline Centric:** Maintenance and build modifications must be presented as a chronological timeline, not a static spreadsheet.
- **Quick Logging:** Logging an event (e.g., "Changed Oil") must require fewer than three taps.
- **Cost Obfuscation:** The "Total Build Cost" component must be hidden by default (behind a tap-to-reveal) to prevent discouraging the user or exposing the cost to significant others.

## States
- **Upcoming Task:** Muted `color-border-subtle`, standard text.
- **Due Task:** Highlighted `color-warning`, pulsing dot.
- **Overdue Task:** Highlighted `color-danger`, bold typography.
- **Completed Task:** Strikethrough text, `color-safe` checkmark, collapses into the historical log.

## Variants
- **The Timeline Node:** A single point on the build log (e.g., "Installed Coilovers - 5/12/2026").
- **The Parts Checklist:** A highly interactive to-do list for a specific project.
- **The Torque Spec Card:** A small, glanceable card that displays nothing but the exact bolt torque for the active procedure.

## Spacing
Timeline nodes are connected by a vertical 2px line. The spacing between nodes is proportional to the time elapsed between events, providing a visual sense of the project's pace.

## Motion
- **Completing a Task:** When a checklist item is marked done, it doesn't just disappear; it physically slides down into the "Completed" section with a heavy `motion-easing-mechanical` drop.

## Accessibility
Timeline structures must be coded as sequential HTML lists (`<ol>`) under the hood so screen readers can accurately convey the chronological order of the build.

## Future Scalability
The Garage Components will eventually integrate with optical character recognition (OCR) via the device camera, allowing a user to snap a photo of a physical parts receipt and have it automatically parsed into a Timeline Node.
