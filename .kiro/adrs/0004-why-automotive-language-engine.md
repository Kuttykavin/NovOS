# ADR 0004: Why Automotive Language Engine (ALE)?

## Status
Accepted

## Context
NovOS targets an automotive, tuner, and performance enthusiast demographic. While the core operating system functionally behaves like a standard desktop OS (with files, settings, and terminals), we want the experience to feel deeply integrated with car culture. However, hardcoding automotive terms (e.g., renaming "File Explorer" to "Trunk" everywhere in the code) makes the codebase confusing for developers who are accustomed to standard OS terminology.

## Decision
We implemented the **Automotive Language Engine (ALE)**, a system-level translation layer.

## Consequences
- **Pros:**
  - **Developer Sanity:** The codebase retains standard, universally understood terminology (`file_explorer`, `Settings`, `ProcessManager`).
  - **User Experience:** The user sees a fully immersive automotive environment (e.g., "Trunk", "ECU Map", "Telemetry").
  - **Configurability:** If a user prefers standard terminology, the ALE can simply be dialed back or disabled, instantly converting the OS back to standard terms without altering application logic.
- **Cons:**
  - **Overhead:** Every UI text render must pass through the ALE for a lookup, which could introduce slight overhead if not optimized (e.g., via static hash maps).
  - **Inconsistency Risk:** If developers hardcode strings in NDL instead of using semantic keys, the immersion breaks.

## Alternatives Considered
- **Hardcoded Automotive Terms:** Rejected because it makes maintaining the OS and onboarding new developers significantly more difficult (e.g., trying to remember that the network stack is called "Intake").
