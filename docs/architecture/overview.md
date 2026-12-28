# Architecture Overview

## Product boundary

Visual OS Studio is a cross-platform desktop IDE for producing bootable operating-system images. It is not itself an operating system and does not emulate one inside its designer.

## Principles

- Rust-first implementation; use C, C++, or assembly only where technically required.
- Start as a modular monolith; split crates only at justified boundaries.
- Keep host IDE concerns independent from target OS implementation details.
- Model backend differences explicitly through capabilities.
- Keep project files versioned and schema-validated.
- Make builds reproducible and observable.
- Future untrusted plugins must run in a constrained sandbox, not in-process.

## Initial crates

- `vos-core`: backend-neutral product identity and shared contracts.
- `vos-platform`: host platform identification and host-specific boundary.

The GUI framework is not selected in M0. A prototype will compare egui/eframe and Slint for designer interaction, docking, accessibility, rendering, packaging, and cross-platform behavior.

## Target architecture

1. Desktop shell and workspace management.
2. Designer document model and visual tree.
3. Project manifest, schema validation, and asset management.
4. Backend capability API.
5. Linux backend (Buildroot first).
6. Custom x86-64 kernel backend (Rust `no_std`, UEFI boot path).
7. Build orchestration and diagnostics.
8. QEMU integration.

## Build-host constraints

Linux image construction commonly requires Linux tooling. Windows hosts will use a managed WSL2 environment; macOS hosts will use a managed Linux VM/container strategy. These do not restrict where the IDE itself runs.

## M0 non-goals

No kernel implementation, bootable image generation, final GUI framework decision, or plugin execution.
