# GUI Framework Spike

This is an isolated comparison workspace. It is intentionally excluded from the root Cargo workspace so the initial foundation CI does not silently inherit GUI framework system dependencies.

## Toolchain

- Rust 1.95+
- eframe 0.38.1 / egui
- Slint 1.19.1

## Run

From this directory:

```bash
cargo run --features egui-spike --bin egui-spike
cargo run --features slint-spike --bin slint-spike
```

Build each candidate separately. Record the host OS, Rust version, clean build time, incremental build time, binary size, runtime behavior, and any platform-specific setup.

## Shared evaluation task

Both applications expose the same minimal three-panel workflow:

- Toolbox: choose Button or Label.
- Design Surface: select a preview element.
- Properties: inspect the selected element and edit its text.

This is a framework feasibility spike, not production Designer code. It does not yet implement drag-and-drop, docking, persistence, keyboard navigation, accessibility validation, or packaging.

## Evaluation checklist

| Area | What to verify |
|---|---|
| Cross-platform | Build and launch on Windows, Linux, and macOS |
| Designer canvas | Custom drawing, selection, hit-testing, zoom, pan |
| Editing model | Property binding and predictable state updates |
| Docking | Resizable panels, tab docking, floating windows |
| Input | Drag-and-drop, shortcuts, keyboard-only operation |
| Accessibility | Screen-reader semantics and focus navigation |
| Rendering | Text quality, DPI scaling, GPU/software fallback |
| Packaging | Native installers and platform-specific dependencies |
| Engineering | Build time, compile errors, dependency/MSRV stability |

## Important

No framework decision should be made from this small prototype alone. In particular, verify real accessibility behavior and docking ergonomics before selecting a framework. The sample has not yet been compiled or run on the three target desktop operating systems.
