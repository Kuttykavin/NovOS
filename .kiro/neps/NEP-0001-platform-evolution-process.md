# NEP-0001: NovOS Enhancement Proposal Process
**Status:** Active | **Date:** 2026-07-01

---

## What is a NEP?

A NEP (NovOS Enhancement Proposal) defines how the NovOS **platform** evolves.

| Document | Purpose |
|----------|---------|
| RFC | How we design a specific feature |
| ADR | What we decided and why |
| NEP | How the platform evolves as a whole |

NEPs are for platform-level decisions that affect:
- Public API evolution
- Deprecation policy
- Version numbering
- Ecosystem direction
- Developer experience standards

Think: Python PEPs, but for NovOS platform evolution.

---

## NEP Types

**Type A — Process**
Changes to the NEP/RFC/ADR process itself.

**Type B — Platform API**
Changes to stable public APIs.
Requires deprecation period.

**Type C — Ecosystem**
Changes affecting third-party developers.
NovKit, package format, NovStore policies.

**Type D — Standards**
New or updated NOV-STD documents.

---

## NEP Template

```markdown
# NEP-NNNN: [Title]
**Type:** A | B | C | D
**Status:** Draft | In Review | Accepted | Rejected
**Author:** [name]
**Date:** YYYY-MM-DD
**Replaces:** NEP-XXXX (if applicable)

## Abstract
One paragraph summary.

## Motivation
Why is this needed? What problem does it solve?

## Specification
Detailed description of the change.

## Backwards Compatibility
What breaks? What is the migration path?

## Reference Implementation
Link to RFC/ADR/code if applicable.

## Rejection Reasons (if rejected)
Why was this not adopted?
```

---

## NEP Index

| NEP | Type | Title | Status |
|-----|------|-------|--------|
| NEP-0001 | A | Platform Evolution Process | Accepted |

*More NEPs will be added as the platform evolves.*
