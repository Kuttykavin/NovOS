# NovOS Engineering Lifecycle

Every feature, subsystem, and architectural change follows this process.
No exceptions.

---

## Stage 1 — Research

**Before writing any code or RFC, answer these questions:**

- What problem are we solving?
- Who has this problem?
- How do they solve it today?
- What do other operating systems do here? (research macOS, Windows, Linux)
- What are the constraints? (performance, memory, API stability)
- What are the risks?

**Output:** A short research note (can be informal, 1–2 paragraphs)

---

## Stage 2 — RFC (Request for Comments)

**File location:** `novos-rfcs/NNNN-short-title.md`

**Template:**

```markdown
# RFC-NNNN: [Title]
**Status:** Draft | In Review | Accepted | Rejected | Superseded
**Author:** [name/session]
**Date:** YYYY-MM-DD

## Summary
One paragraph. What is this? Why does it matter?

## Motivation
What problem does this solve? Who benefits?

## Detailed Design
How does it work? Include:
- API surfaces (structs, traits, functions)
- Data flow diagrams if helpful
- Error handling
- Edge cases

## Alternatives Considered
What else was considered? Why was this chosen?

## Unresolved Questions
What is still unknown? What needs more research?

## Impact
- Breaking changes?
- Performance impact?
- Memory impact?
- API stability tier affected?
```

---

## Stage 3 — Prototype (Optional)

**When to prototype:**
- High technical risk ("can we actually do this in no_std?")
- Unknown performance characteristics
- API design uncertainty

**Prototype rules:**
- Clearly marked as throwaway code
- Never shipped to production
- Used to answer specific questions only

---

## Stage 4 — Architecture Review

**Checklist:**
- [ ] Does this follow all 10 Engineering Rules?
- [ ] Is every subsystem's responsibility still single?
- [ ] Are interfaces defined before implementations?
- [ ] Is the public API stable?
- [ ] Can the implementation be replaced later?
- [ ] Does it scale to 100+ apps?
- [ ] Does it follow the dependency direction?
  - `Kernel → Services → NDL → NovUI → Applications`

**Red flags that require redesign:**
- Circular dependencies
- Kernel knowing about NovUI
- Apps calling raw framebuffer
- Duplicated logic across subsystems
- API that can't be versioned

---

## Stage 5 — ADR (Architecture Decision Record)

**File location:** `.kiro/adrs/NNNN-short-title.md`

**Template:**

```markdown
# ADR-NNNN: [Title]
**Status:** Accepted | Deprecated | Superseded by ADR-XXXX
**Date:** YYYY-MM-DD

## Context
What was the situation that required a decision?

## Decision
What was decided?

## Rationale
Why was this decided? What alternatives were rejected and why?

## Consequences
**Positive:**
- ...

**Negative / tradeoffs:**
- ...

**Risks:**
- ...
```

---

## Stage 6 — Implementation

**Rules:**
- Follow the RFC exactly — deviations require RFC update
- One subsystem at a time
- No scope creep — if you discover something new, file a new RFC
- All public APIs documented with comments
- No raw framebuffer calls in app code
- No hardcoded user-visible strings (use NCL/ALE)

**Code quality checklist:**
- [ ] Single responsibility per module
- [ ] No duplicate logic
- [ ] Public APIs have doc comments
- [ ] Error cases handled explicitly
- [ ] No `unwrap()` in production paths
- [ ] No `unsafe` without comment explaining why it's safe

---

## Stage 7 — Code Review

**Review checklist:**
- [ ] Follows Engineering Constitution
- [ ] RFC was followed
- [ ] All 10 Engineering Rules respected
- [ ] No API stability regressions
- [ ] Tests written (where possible in no_std)
- [ ] Documentation updated

---

## Stage 8 — Testing

**In NovOS (no_std constraints):**
- Boot and run manually in QEMU
- Verify via serial output
- Visual verification of NDL components via Sandbox
- Dev Overlay confirms no memory leaks
- NovUI Sandbox confirms all widget states render correctly

**Future (when testing infrastructure exists):**
- Unit tests for pure logic (allocator, layout engine, ALE translation)
- Integration tests via QEMU automation
- NDL visual regression tests via screenshot comparison

---

## Stage 9 — Documentation

**Every shipped feature must have:**

1. **Module doc comment** (`//!` at top of file)
   - What it does
   - How it fits in the architecture
   - Example usage

2. **Public API comments** (`///` on every pub fn/struct/trait)

3. **Architecture note** in `.kiro/` if it affects system design

4. **Changelog entry** (brief, user-facing description)

---

## Stage 10 — Benchmark

**Before shipping any performance-sensitive subsystem:**
- Measure frame time with Dev Overlay
- Measure memory before/after
- Measure layout time for complex view trees
- Document baseline and result

**Rule 8:** Measure before optimizing.
Never optimize without data.

---

## Stage 11 — Release

**Checklist:**
- [ ] Build is clean (`cargo build --release` — zero errors)
- [ ] All new features work in QEMU
- [ ] Dev Overlay shows no regressions
- [ ] Sandbox shows all widgets correct
- [ ] Context capsule updated
- [ ] Changelog updated
- [ ] Version bumped if public API changed

---

## Stage 12 — Maintenance

After release, a subsystem enters maintenance mode:
- Bug fixes only
- No new features without new RFC
- Performance improvements allowed (with benchmarks)

---

## Stage 13 — Deprecation

When a better solution exists:
1. Mark old API `#[deprecated]` with message pointing to replacement
2. Write migration guide
3. Set timeline (minimum 1 major version)
4. File ADR documenting the decision

---

## Stage 14 — Replacement

After deprecation period:
1. Remove old code
2. Update all internal callers
3. Update documentation
4. ADR marked as superseded

---

## Quick Reference

| Stage | Document | Location |
|-------|----------|----------|
| Research | Notes | informal |
| RFC | `NNNN-title.md` | `novos-rfcs/` |
| ADR | `NNNN-title.md` | `.kiro/adrs/` |
| Implementation | Rust source | `src/` |
| Documentation | Inline + `.kiro/` | varies |
| Changelog | Entry | `CHANGELOG.md` |
