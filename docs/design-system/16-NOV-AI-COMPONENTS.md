# 16. NOV AI Components

## Purpose
NOV AI Components are the visual interface for the system's embedded intelligence. Because NOV AI acts as a digital co-driver, its UI must feel conversational, highly contextual, and non-intrusive. It should feel like asking a master mechanic standing next to you for advice.

## Usage Rules
- **Never Obscure Data:** The AI chat interface must never completely cover the active workspace. It should slide in from the side or exist as a floating, blurred overlay.
- **Action-Oriented:** The AI should not just provide text answers. If it diagnoses a problem, it must provide a Button Component to execute the fix (e.g., "Clear Code").
- **Visual Citations:** If the AI references a wiring diagram, it must display a thumbnail of that diagram that the user can tap to expand.

## States
- **Listening/Processing:** A subtle, glowing animation (`color-primary`) indicating the inference engine is running.
- **Responding:** Text streams in dynamically, but at a controlled, readable pace (not a massive block of text appearing instantly).
- **Idle:** Collapses into a small icon on the Action Bar.

## Variants
- **The Chat Overlay:** A conversational thread for complex, multi-step diagnostics.
- **The Context Tooltip:** A tiny popup. (e.g., User long-presses "VE Table"; the tooltip appears with a 2-sentence explanation of Volumetric Efficiency).
- **The AI Action Button:** A button embedded in standard OS alerts (e.g., a "Check Engine" notification has a "Diagnose with AI" button).

## Spacing
AI text responses use `font-line-height-reading` (1.5) to ensure maximum legibility for complex mechanical explanations, even if the user is in the dense "Builder" profile.

## Motion
- **Invocation:** Slides out smoothly from the edge of the screen using a fast easing curve.
- **Processing:** A continuous, rhythmic pulse of the AI icon, mimicking a heartbeat or data stream.

## Accessibility
NOV AI components natively support Text-to-Speech (TTS). A "Read Aloud" button is permanently affixed to the top of the AI overlay, allowing a mechanic underneath a car to hear the diagnostic steps without looking at the screen.

## Future Scalability
The AI components are designed to accept multimodal input. In the future, a user can click a "Camera" icon in the AI chat, point their tablet at a physical engine bay, and ask "Which one of these is the MAP sensor?", prompting the AI to draw an AR circle over the live video feed.
