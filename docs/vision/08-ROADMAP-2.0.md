# Roadmap 2.0

## From Kernel to Ecosystem

The underlying architecture of NovOS (the Ignition Kernel, Scheduler, Memory Manager, VFS, NovRuntime, and NovPack) is stable. 

Roadmap 2.0 does not rewrite the foundation; it builds the house on top of it. This roadmap outlines the phased execution of the Vision Refactor.

### Phase 1: The Automotive Language Engine (ALE)
**Focus:** Translating raw OS data into automotive context.
- Develop the ALE middleware to intercept file types (`.bin`, `.csv`, `.log`).
- Implement the three core Experience Profiles (Explorer, Enthusiast, Builder).
- Replace the traditional window manager with the adaptive Dashboard and Garage concepts.

### Phase 2: First Boot & Onboarding
**Focus:** The Out-of-Box Experience (OOBE).
- Build the "First 10 Minutes" workflow.
- Implement the hardware detection sequence (plugging into a vehicle for the first time).
- Create the educational overlays for the Explorer profile.

### Phase 3: Core First-Party Tools
**Focus:** Replacing the most common fragmented software.
- **NovDiag:** The native OBD2 / CAN diagnostic tool.
- **NovTune:** The native hex editor and 3D map viewer for ECU files.
- **NovLog:** The native high-hertz telemetry grapher.

### Phase 4: The Network & Ecosystem
**Focus:** Community and Marketplace.
- Launch the NovOS Marketplace for apps, tunes, and 3D files.
- Integrate NOV AI into the system Action Bar.
- Enable OS-level "Build" sharing and remote diagnostic sessions.
