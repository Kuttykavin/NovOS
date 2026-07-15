# ADR 0005: Why TOML Manifests?

## Status
Accepted

## Context
As NovOS scales into a platform, it needs an Application Manifest System so the OS knows what apps are installed, what permissions they require, and how to launch them. We initially debated creating a compiled binary manifest format (`.nmf`) for performance reasons.

## Decision
For NovOS 1.0, we will use **TOML (`manifest.toml`)** for application manifests, which the OS will parse into an internal struct (`AppManifest`).

## Consequences
- **Pros:**
  - **Simplicity:** TOML is highly readable for humans, making it easy for third-party developers to write and debug manifests for their apps.
  - **Development Speed:** We avoid the premature optimization of building and maintaining a custom binary compiler for manifests.
  - **Tooling:** TOML parsers already exist and are well-tested.
- **Cons:**
  - Parsing TOML at OS boot or app launch is slower than loading a pre-compiled binary format.

## Alternatives Considered
- **Compiled Binary Format (`.nmf`):** Rejected as a premature optimization. While a binary format would eliminate parsing overhead at runtime, it significantly complicates the developer workflow and build tools. Once the platform is stable and performance metrics indicate manifest parsing is a bottleneck, we can introduce a compilation step.
