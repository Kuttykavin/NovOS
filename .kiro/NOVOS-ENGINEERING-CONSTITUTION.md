# NovOS Engineering Constitution
**Version 1.0 — Founding Engineering Document**

*This document governs every engineering decision in NovOS.
It is not a roadmap. It is not a feature list.
It is the process and principles that produce consistent, high-quality decisions over many years.*

---

## Why This Document Exists

Projects fail not because developers aren't smart enough.
They fail because decisions made on day 10 break assumptions from day 100.

This constitution prevents that.

Every engineer, every AI session, every contributor reads this first.
No exceptions.

---

## The 8 Pillars

### Pillar 1 — Product Engineering
Never code first.

```
Idea → Research → RFC → Review → ADR → Implementation → Testing → Documentation → Release
```

Every feature follows this lifecycle.
No exceptions.

### Pillar 2 — Architecture
Every feature starts from architecture, not code.

```
Feature → Architecture Diagram → Interfaces → Responsibilities → Implementation
```

Never: `Idea → Code → Fix later`

### Pillar 3 — Platform Thinking
Before building anything, ask: "Can another developer reuse this?"

Build general. Specialize later.
```
Button → Garage uses it
       → Settings uses it
       → Terminal uses it
       → Browser uses it
```

### Pillar 4 — Product Thinking
Every feature must answer:
- Who is using this?
- Why do they need it?
- What problem does it solve?
- Will they use it every day?
- Is there a simpler solution?

### Pillar 5 — Scalability
Before shipping, ask:
- Does this work with 5 apps?
- 20 apps?
- 100 apps?
- 1000 apps?

If the answer is no to any — redesign first.

### Pillar 6 — Maintainability
Every subsystem must be replaceable without changing applications.

```
Today:  Framebuffer
Future: GPU Renderer
Result: Zero application changes
```

Interfaces are the contract. Implementations are replaceable.

### Pillar 7 — Extensibility
Ask: "Can someone build something we never imagined?"

If yes — the architecture is good.
If no — it's too coupled.

### Pillar 8 — Longevity
Ask: "In 2035, would we still be happy maintaining this?"

If no — redesign the architecture now.
The cost of a bad architecture grows exponentially with time.

---

## The 10 Engineering Rules

These are non-negotiable. Every PR, every session, every decision.

**Rule 1: Architecture before implementation.**
Never write production code without a design decision documented.

**Rule 2: Everything must be reusable.**
If it can only be used in one place, question whether it belongs in the platform.

**Rule 3: Every subsystem has exactly one responsibility.**
If you can't describe a module in one sentence, it's doing too much.

**Rule 4: Never duplicate logic.**
One source of truth. Always. If you find duplication, the first task is to extract it.

**Rule 5: Every public API must remain stable.**
Once something is public, other code depends on it.
Breaking changes require an RFC, a deprecation period, and a migration path.

**Rule 6: Every subsystem must be replaceable.**
The kernel doesn't know NovUI exists.
NovUI doesn't know which display driver is active.
NDL doesn't know which app is using it.
This is not an accident — it's a discipline.

**Rule 7: Think five years ahead.**
Apple asks: "How should buttons work for the next 10 years?"
We ask: "How should NovUI's App trait work for the next 100 applications?"

**Rule 8: Measure before optimizing.**
No premature optimization.
Profile first. Optimize with data.
Document what was measured and what changed.

**Rule 9: User experience is more important than clever engineering.**
The best architecture is invisible to the user.
If a technically elegant solution makes the product worse — choose the user.

**Rule 10: Every commit should make NovOS easier to extend.**
Not just "adds a feature."
Every change should leave the codebase more capable of future changes.

---

## Performance Budgets

Every subsystem must respect these predefined performance budgets to ensure NovOS always feels instantaneous and fluid.

| Action                | Target      |
| --------------------- | ----------- |
| Boot to desktop       | **<800 ms** |
| App launch            | **<250 ms** |
| Open launcher (Nova)  | **<100 ms** |
| Switch workspace      | **<150 ms** |
| Notification          | **<30 ms**  |
| Window open animation | **<120 ms** |

---

## Motion Guidelines (NDL)

Visual polish and consistency are non-negotiable. Every animation across the system must feel like it belongs to the same platform.

- **Window opens**: 180ms
- **Dock hover**: 120ms
- **Launcher fade**: 150ms
- **Notification**: 220ms

---

## The Engineering Lifecycle

Every subsystem follows this. No shortcuts.

```
1.  Research      — understand the problem space
2.  RFC           — formal proposal with alternatives considered
3.  Prototype     — optional, for high-risk/unknown areas
4.  Arch Review   — team/AI review of the design
5.  ADR           — record the decision and why
6.  Implementation — code it
7.  Code Review   — review against constitution + rules
8.  Testing       — unit, integration, manual
9.  Documentation — public API docs, internal notes
10. Benchmark     — measure impact on performance
11. Release       — ship with changelog
12. Maintenance   — bug fixes, minor improvements
13. Deprecation   — if something better exists, mark deprecated
14. Replacement   — clean removal after migration period
```

---

## What We're Building

We are not building an operating system.
We are building **the engineering platform that an operating system sits on**.

```
Platform
│
├── SDK (NovKit)
├── APIs (stable, versioned)
├── Apps (built on APIs)
├── Third-party apps (built on same APIs)
└── Ecosystem (built on third-party apps)
```

The goal:
```
Build Platform
     ↓
Build SDK
     ↓
Build APIs
     ↓
Build Apps
     ↓
Enable Others to Build Apps
     ↓
Build Ecosystem
```

That is how projects become platforms.
That is how platforms become companies.

---

## Subsystem Ownership

Every subsystem has:
- A single owner (responsible for decisions)
- A single responsibility (one sentence description)
- A public API (stable, documented)
- A replacement plan (how would we replace it?)
- A version (semantic, independent of OS version)

| Subsystem | Owner | Responsibility |
|-----------|-------|---------------|
| Kernel | NovOS Core | Hardware abstraction, process isolation |
| NDL | Design | Visual language, one source of design truth |
| NovUI | Platform | Declarative app framework |
| NCL/ALE | Language | All user-visible text translation |
| WM | Platform | Window lifecycle, z-order, input routing |
| Platform Layer | Platform | Manifest, permissions, events, services |
| Apps | Applications | First-party user-facing applications |

---

## API Stability Tiers

**Tier 1 — Core (never breaks)**
- App trait
- Canvas trait
- NDL color/spacing constants
- WinId, AppId, EventKind

**Tier 2 — Stable (semver, deprecation notice)**
- View constructors
- Widget kinds
- Platform event types
- Permission enum

**Tier 3 — Internal (may change)**
- Layout engine internals
- Renderer implementation
- Service implementation details

**Tier 4 — Experimental (explicit opt-in)**
- New features in RFC state
- Preview APIs
- Dev tools

---

## The North Star

> "Every interaction should feel as refined as driving a premium car."

This is not a UX principle.
This is an **engineering principle**.

It means:
- APIs should feel as smooth to use as a premium product
- Abstractions should fit the problem perfectly — not too tight, not too loose
- Complexity should be hidden, not exposed
- The right thing should be easy; the wrong thing should be hard

If an engineer finds our APIs confusing, unintuitive, or inconsistent —
that is an engineering failure, not a documentation problem.

---

## On AI-Assisted Development

NovOS is being built with AI assistance.
The Engineering Constitution applies equally to AI sessions.

Every AI session should:
1. Read the context capsule
2. Check the product spec before adding features
3. Follow the engineering lifecycle
4. Produce code that follows all 10 rules
5. Update documentation alongside implementation

The AI is a tool. The constitution governs the tool.

---

*"The biggest difference between a great engineering project and a great product
isn't the code — it's having a disciplined process that produces consistent,
high-quality decisions over many years."*

*NovOS Engineering Constitution v1.0*
*"If Apple were starting from zero in 2026, how would they organize this project?"*
