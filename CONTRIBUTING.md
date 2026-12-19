# Contributing to `pocket3d-rs`

Thank you for contributing! Before opening a PR, please check:

1. **MIT License Purity:** Only submit original code or MIT/Apache-2.0/BSD-compatible contributions. Never copy GPL/AGPL code (e.g. from `sculta`).
2. **Zero-Dependency Core:** Keep `pocket3d-core`, `pocket3d-lang`, `pocket3d-render`, `pocket3d-rig`, and `pocket3d-mcp` strictly `std`-only unless a proposal justifies an optional feature-gated crate.
3. **ARM64 First:** Verify your changes compile cleanly and pass tests on `aarch64` (Android/Linux/macOS) as well as `x86_64`.
4. **Tests & Benchmarks:** Run `cargo test --workspace` and include unit tests for new primitives, DSL syntax, or renderer features.
