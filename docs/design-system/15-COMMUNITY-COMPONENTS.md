# 15. Community Components

## Purpose
Community Components facilitate OS-level social interaction. They must strip away the toxicity and bloat of traditional social media and focus entirely on the engineering and mechanical achievements of the vehicle build.

## Usage Rules
- **Data over Opinions:** A "Community Build" post must prioritize the parts list, the dyno graph, and the telemetry log over the user's text description.
- **No Infinite Scrolling:** The feed is not designed to hijack attention. It is paginated or explicitly limited to updates from followed vehicles.
- **The "Clone" Primitive:** Every public parts list must feature a prominent "Clone" button to import that setup into the local Garage.

## States
- **Local/Private Draft:** Indicated by a lock icon and muted styling.
- **Published:** High contrast, visible to the network.
- **Live Diagnostics (SOS):** Flashing `color-primary` beacon indicating a user is currently broadcasting their live OBD2 stream for help.

## Variants
- **Build Feed Card:** A dense summary containing a vehicle thumbnail, the latest modification text, and a mini sparkline of a recent datalog.
- **Remote Diagnostics Overlay:** A transparent window that allows a remote tuner to view the local user's Dashboard as if they were sitting in the passenger seat.
- **Reputation Badge:** A small icon (e.g., a gold wrench) indicating a user is a verified master mechanic or highly rated tuner in the Marketplace.

## Spacing
Community cards require `space-lg` (24px) margins between them to prevent visual fatigue, as they contain highly dense technical data rather than simple photos.

## Motion
- **Cloning a Build:** Clicking the "Clone" button triggers an animation where the parts list visibly shrinks and flies down into the local "Garage" icon on the Action Bar, providing clear confirmation of the action.

## Accessibility
All shared telemetry graphs must include an auto-generated text summary (provided by the NovOS backend) so users who cannot read the visual graph can still understand the performance data being shared.

## Future Scalability
Community components will eventually support WebRTC voice integration, allowing a remote tuner to talk directly to the driver while analyzing the live telemetry feed overlay.
