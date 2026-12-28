# ADR 0001: Rust-first modular monolith

- Status: Accepted
- Date: 2026-12-28

## Context

Visual OS Studio targets Windows, Linux, and macOS with multiple OS build backends. Creating many crates before boundaries stabilize adds unnecessary coordination overhead.

## Decision

Use Rust as the primary language and begin with a small Cargo workspace. Add crates when a subsystem has a clear API and independent testing value. Permit C/C++/assembly where technically necessary. Keep the GUI framework undecided until a comparative prototype is evaluated.

## Consequences

- Shared logic is testable independently of GUI and target OS.
- Host-specific behavior is isolated behind platform APIs.
- Backend capabilities remain explicit rather than flattened into a lowest-common-denominator API.
