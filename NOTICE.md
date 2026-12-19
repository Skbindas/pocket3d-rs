# Third-Party Notices & Clean-Room Attribution

`pocket3d-rs` is **100% pure MIT-licensed Rust** with **zero external crate dependencies** and **zero GPL/copyleft code**.

## Design Inspiration & Compatible Ecosystem (MIT)

- **[Bndrwe/bob](https://github.com/Bndrwe/bob)** (MIT License, Copyright (c) 2026 Andrew) — Inspired the compact, agent-first 3D modeling DSL, machine-readable watertight/near-miss mesh diagnostics, and self-contained path-tracing workflow. `pocket3d-rs` is an independent clean-room Rust implementation engineered natively for Android ARM64 (`aarch64`) as well as desktop/server platforms where Rattle (x86-64 Linux only) cannot run.
- **Optional MIT Companion Ecosystem (documented in `ROADMAP.md`, not bundled):**
  - **[wrong-nebula/jolteon](https://github.com/wrong-nebula/jolteon)** (MIT) — Advanced headless Rust renderer/lighting target integration.
  - **[wrong-nebula/bonedry](https://github.com/wrong-nebula/bonedry)** (MIT) — Headless Rust rigging, kinematics, and procedural animation target integration.

## License Purity Policy

Do **not** copy or vendor GPL/AGPL/LGPL code (including `wrong-nebula/sculta`, which is GPL-3.0) into `pocket3d-rs`. All PRs must remain compatible with the MIT License.
