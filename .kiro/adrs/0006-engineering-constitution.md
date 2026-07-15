# ADR-0006: Adopt Engineering Constitution
**Status:** Accepted
**Date:** 2026-07-01

## Context

NovOS has grown from a kernel prototype to a platform with:
- A kernel (memory, scheduler, process, syscalls, ELF)
- A design language (NDL 1.0, frozen)
- A UI framework (NovUI)
- A platform layer (manifest, permissions, events, services)
- Multiple applications

At this scale, ad-hoc decisions compound into architectural debt.
The project needs a governing document that outlives any single session.

The question shifted from "what feature to build next?" to
"what engineering process produces consistent quality over years?"

## Decision

Adopt the NovOS Engineering Constitution as the governing document
for all engineering decisions.

Key commitments:
1. All features follow the 14-stage Engineering Lifecycle
2. All architectural decisions are recorded as ADRs
3. All major features go through RFC process first
4. The 10 Engineering Rules are non-negotiable
5. The 8 Pillars guide product and architecture thinking

## Rationale

**Why now?**
The cost of establishing process increases with codebase size.
A 5,000-line codebase is the right time. At 50,000 lines it's much harder.

**Why a constitution vs. a style guide?**
Style guides govern code formatting. Constitutions govern decisions.
NovOS needs decisions governed, not formatting.

**Why 10 rules vs. more?**
10 rules can be memorized. 50 rules get ignored.
Every rule must survive the question: "Would we break NovOS without this?"

## Consequences

**Positive:**
- Every AI session has clear constraints
- Every contributor knows the standard
- Breaking changes require process (RFC + ADR), preventing accidents
- Decisions are recorded and searchable

**Negative / tradeoffs:**
- Process adds overhead to simple changes
- Requires discipline to follow when moving fast

**Mitigation:**
Simple bug fixes and cosmetic changes skip to Stage 6.
Only architectural decisions require full lifecycle.

## Documents Created

- `.kiro/NOVOS-ENGINEERING-CONSTITUTION.md`
- `.kiro/process/ENGINEERING-LIFECYCLE.md`
- `novos-rfcs/0005-state-and-data-flow.md`
