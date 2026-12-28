# GUI Framework Evaluation — Preliminary

Status: **prototype only; no framework selected**

## Candidates

| Candidate | Pinned spike version | Relevant strengths | Risks to validate |
|---|---:|---|---|
| egui + eframe | eframe 0.38.1 | Rust-first immediate-mode UI; native Windows, Linux, and macOS support; direct control over custom canvas rendering | Accessibility maturity, retained document model integration, and native-feeling text/input behavior |
| Slint | 1.19.1 | Declarative UI language, reactive property binding, native desktop support, and an AccessKit-backed accessibility feature | IDE-grade docking/workspace ecosystem, custom canvas interaction complexity, and introducing a second UI description language |

## Preliminary technical notes

### egui / eframe

- eframe uses wgpu by default and supports a Glow renderer option.
- egui_dock 0.23.0 provides tab movement, split/resize operations, and detached windows.
- The current eframe 0.38.1 release declares Rust 1.95 as its minimum supported Rust version. The spike is isolated and declares that MSRV; the root workspace's MSRV has not been changed.

References:
- https://docs.rs/eframe/0.38.1/eframe/
- https://docs.rs/egui_dock/0.23.0/egui_dock/
- https://crates.io/crates/eframe/0.38.1

### Slint

- Slint supports native desktop targets and describes UI in its own declarative `.slint` language.
- The Winit backend can expose UI semantics to assistive technologies through its AccessKit accessibility feature.
- Its UI language may improve layout productivity, but Visual OS Studio must still own a backend-neutral document model; the .slint UI tree must not become the persisted OS Designer document format.

References:
- https://docs.rs/slint/1.19.1/slint/
- https://docs.slint.dev/latest/docs/slint/reference/gestures/toucharea/
- https://docs.slint.dev/latest/docs/slint/reference/std-widgets/views/lineedit/

## Current recommendation

Do not select a winner yet. The initial spike only proves that both candidates can express a three-panel interaction. It does **not** establish drag-and-drop quality, docking quality, accessibility conformance, packaging behavior, or performance on all three host operating systems.

The next evaluation pass must:
1. Build both binaries from a clean checkout on Windows, Linux, and macOS.
2. Add real drag-and-drop from Toolbox to Design Surface.
3. Add a resizable/dockable workspace layout.
4. Test keyboard-only navigation and screen-reader output.
5. Record clean build time, incremental build time, and release binary size.
6. Keep the same domain model and interaction acceptance criteria for both candidates.

Only after those checks should ADR 0003 record a framework decision.
