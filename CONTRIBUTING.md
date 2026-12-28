# Contributing

Install the stable Rust toolchain. The repository toolchain file requests rustfmt and clippy.

Before opening a pull request, run:

```sh
cargo fmt --all -- --check
cargo check --workspace --all-targets
cargo test --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
```

Keep unsafe Rust forbidden unless a reviewed architecture decision justifies it. Prefer focused changes with tests. Do not add GUI/backend dependencies without an architecture decision record.
