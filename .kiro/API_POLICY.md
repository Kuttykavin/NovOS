# NovOS API Policy

This document defines the rules for how APIs are structured, versioned, and exposed within the NovOS platform. 

As a platform, we must be highly disciplined about what we expose to third-party developers. Breaking an internal API is an inconvenience; breaking a public API breaks the ecosystem.

## 1. API Classifications

All APIs in NovOS must fall into one of the following three categories:

### Public APIs
- **Definition:** APIs explicitly documented and exposed for third-party application developers.
- **Stability Guarantee:** High. Once a Public API is released in a stable NovOS version (e.g., 1.0), it cannot be broken or removed until a major version bump (e.g., 2.0). 
- **Examples:** NDL UI component constructors, Event Bus subscription traits, standard FS read/write traits.

### Internal APIs
- **Definition:** APIs used by the OS to talk to itself. These are strictly for first-party system components.
- **Stability Guarantee:** None. The core team can refactor, rename, or delete these at any time. Third-party apps that attempt to hack access to these will break.
- **Examples:** Raw framebuffer rendering functions, hardware driver interfaces, `LifecycleManager` internal state mutations.

### Experimental APIs
- **Definition:** APIs that are public but still under active design.
- **Stability Guarantee:** Low. They are available for developers to test, but they may change in minor point releases.
- **Usage:** Must be gated behind a specific feature flag (e.g., `#[cfg(feature = "experimental_obd")]`) and clearly documented as unstable.

## 2. Naming Conventions

Internal systems must use clear, descriptive, and boring names. 

**Rule:** Do not use branded or "clever" names for internal structs or modules until they are exposed to the user.
- **Good:** `ApplicationManager`, `EventBus`, `PermissionManager`
- **Bad:** `NovaRuntime`, `SynapseCore`, `Gatekeeper`

The branding and automotive immersion (via the Automotive Language Engine) happens at the UI layer, not in the internal Rust structs.

## 3. Versioning

NovOS follows Semantic Versioning (SemVer) for the Public API surface:
- **Major (X.0.0):** Breaking changes to Public APIs. Requires apps to update their manifest `os_version`.
- **Minor (0.X.0):** New Public APIs added in a backwards-compatible manner.
- **Patch (0.0.X):** Bug fixes and performance improvements. No API surface changes.
