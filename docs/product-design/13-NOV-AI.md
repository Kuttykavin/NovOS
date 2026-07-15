# 13. NOV AI

## Why does this exist?
Generic AI chatbots are virtually useless for precise automotive engineering because they lack context and domain-specific training. NOV AI exists to provide an embedded, context-aware "master mechanic" and "lead calibrator" directly into the OS. It doesn't just know what a mass airflow sensor is; it knows the mass airflow sensor scaling for your specific Subaru.

## How does it improve the automotive journey?
It eliminates the endless cycle of forum hunting. When a user sees a strange oscillation in their datalog, they don't have to take a screenshot, upload it to a web browser, and wait for a reply. They simply highlight the telemetry graph, invoke NOV AI, and get an immediate, expert analysis of that exact data point.

## How does it connect with the rest of NovOS?
NOV AI is the analytical engine for the entire ecosystem. It intercepts **Notifications** to provide context for warnings. It powers the natural language engine in **Nova**. It reads the active vehicle state from the **Garage**, ensuring its advice is perfectly tailored to the car currently being worked on.

## How does it adapt for Explorer, Enthusiast, and Builder users?
- **Explorer:** Acts as a patient teacher. Explains basic concepts using metaphors (e.g., "Think of the battery like a water tank...").
- **Enthusiast:** Acts as a shop manual. Quickly pulls up torque specs, wiring diagrams, and maintenance schedules.
- **Builder:** Acts as a co-calibrator. Analyzes hex data, suggests changes to VE tables based on target AFRs, and identifies subtle knock events in raw data logs.

## User Goals & Workflow
- **Goal:** Get instant, hyper-specific automotive answers without leaving the workflow.
- **Workflow:** Select data -> Invoke AI via Action Bar -> AI analyzes context -> AI provides answer and actionable buttons (e.g., "Execute Tune Change").

## Navigation & Interactions
- Seamless overlay that blurs the background but keeps the context visible.
- Clickable actions within the AI response (the AI can trigger OS commands).

## Component Hierarchy & IA
```text
IntelligenceManager (Root)
├── ContextGatherer (Pulls data from WindowManager & Garage)
├── InferenceRouter (Local vs. Cloud LLM routing)
└── ConversationalUI
```

## Mermaid Diagram
```mermaid
sequenceDiagram
    participant User
    participant NovLog (Window)
    participant AI
    participant Garage
    
    User->>NovLog: Highlights erratic RPM trace
    User->>AI: "Why is it doing this?"
    AI->>Garage: Get Active Vehicle Specs
    Garage-->>AI: "2004 Corvette, Cammed"
    AI->>NovLog: Read highlighted telemetry data
    AI->>User: "Due to your aggressive camshaft, RPM oscillation at idle is expected. Try adjusting the idle timing target."
    AI->>User: Action: [Open Idle Timing Map]
```

## Future Expansion
- **Live Driving Coach:** Using GPS and accelerometer telemetry to provide real-time auditory coaching on a race track (e.g., "Brake 50 feet later into Turn 1").
