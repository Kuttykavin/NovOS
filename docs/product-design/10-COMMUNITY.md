# 10. Community

## Why does this exist?
Car culture is inherently social, yet digital car culture is fragmented across dozens of aging web forums and closed social media groups. The Community specification exists to make collaboration a fundamental, OS-level primitive.

## How does it improve the automotive journey?
Instead of a user typing out a massive forum post describing their car's specs and trying to attach a datalog that the forum software rejects for being too large, NovOS allows them to simply click "Share Build" in their Garage. The OS perfectly packages their mods list, their live telemetry, and their photos into a beautiful, native format that anyone else on the network can view and interact with.

## How does it connect with the rest of NovOS?
The Community network acts as a global namespace for the **Garage**. It allows **Nova** to search across other users' public builds. It powers the remote diagnostics feature, allowing a tuner to view a client's **Dashboard** telemetry across the world.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Follows builds to learn. Asks questions. Uses "Clone" to copy a parts list.
- **Enthusiast:** Actively logs their weekend track days to their public profile.
- **Builder:** Acts as a remote tuner, receiving secure telemetry streams from clients' Garages to help them troubleshoot complex issues.

## User Goals & Workflow
- **Goal:** Share physical automotive progress seamlessly with the digital world.
- **Workflow:** Finish mechanical work -> Open Garage -> Click "Publish Update" -> Network broadcasts to followers.

## Navigation & Interactions
- **The "Help" Button:** An OS-level SOS button. A user can broadcast their live OBD2 data to a verified mechanic on the network for remote troubleshooting.
- **Clone:** A button on any public build that instantly imports the public parts list into the user's local Garage as a "Shopping List."

## Component Hierarchy & IA
```text
NetworkManager (Root)
├── BuildPublisher (Sanitizes Garage data for public view)
├── FeedGenerator
└── RemoteDiagnosticTunnel (Secure P2P telemetry relay)
```

## Mermaid Diagram
```mermaid
graph TD
    UserA[User A: Needs Help] --> SOS[Click: Remote Diagnostics]
    SOS --> Network[NovOS Cloud]
    
    Network --> UserB[User B: Verified Builder]
    UserB --> Accept[Accept Session]
    
    Accept --> Tunnel[RemoteDiagnosticTunnel]
    Tunnel --> UserB_Dash[User B sees User A's live Dashboard]
```

## Future Expansion
- **Track Day Lobbies:** Local mesh networking. When multiple NovOS devices are at the same physical GPS coordinate (a race track), they auto-form a local leaderboard and telemetry-sharing lobby.
