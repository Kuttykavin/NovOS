# Design Philosophy

## Form Meets Horsepower

The design of NovOS is driven by physical context. Unlike a traditional OS, which assumes the user is sitting comfortably at a desk in a well-lit room, NovOS assumes the user is in a less-than-ideal environment: underneath a car chassis, in the passenger seat of a race car pulling G-forces, or in a dimly lit, oily workshop.

### 1. Interface is Secondary to the Vehicle
The operating system must never distract from the car. The UI should be quiet, confident, and highly legible. If an engine is knocking, NovOS shouldn't bury that warning under generic notifications; it should present critical data instantly.

### 2. The Physical Reality of the User
- **Touch and Gloves:** Hitboxes for critical buttons must be large enough to be tapped by a mechanic wearing nitrile gloves.
- **High Contrast:** The UI must be perfectly readable in the glaring sun of a track day. "Dark mode" is not an aesthetic choice; it is a functional requirement for working in the cabin of a car at night without blinding the driver.
- **Glanceability:** Telemetry and gauges must convey information in a fraction of a second. The user cannot spend five seconds interpreting a graph while tuning a vehicle on a dyno.

### 3. Purpose-Built Typography
We eschew default system fonts for typography engineered for data density and numerical legibility. Monospaced numbers are mandatory for all telemetry readouts to prevent the UI from jittering as values fluctuate rapidly.

### 4. No Abstract Metaphors
A "Desktop" is for paper. A "Window" is for looking outside. 
In NovOS:
- The Desktop is the **Dashboard**.
- Folders are **Garages** or **Builds**.
- Applications are **Tools** kept in the **Toolbox**.

By aligning the digital terminology with the physical reality, cognitive load is drastically reduced.
