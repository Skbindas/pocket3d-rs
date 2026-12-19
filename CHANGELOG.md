# Changelog

## [0.2.0] - 2026-12-19

Phase 2 release — CSG booleans, smooth shading, procedural shaders, denoising, ARM NEON SIMD, and cross-platform CI:

- **Exact BSP-Tree CSG Booleans (`pocket3d-core/src/csg.rs`)**: `add`/`union`, `cut`/`subtract`, and `intersect` with volume-verified unit tests (`0.136 ms` `box \ box` on Android ARM64).
- **New Solids & Ops**: `bevel_box` (`0.006 ms`), `vase` (lathe profile solid), `Mesh::lathe`, `Mesh::extrude`, `shell`, and `smooth` (area-weighted vertex normals).
- **Procedural 3D Shaders**: `wood`, `marble`, `checker`, and `brushed` evaluated natively in `pocket3d-render`.
- **Smooth Path Tracing + Denoiser**: Smooth barycentric normal interpolation + edge-preserving 3×3 bilateral denoiser (`denoise=1`).
- **ARM NEON SIMD**: Hardware `std::arch::aarch64` NEON acceleration helper with portable fallback for `x86_64`.
- **Cross-Platform Release CI**: Added Windows (`x86_64-pc-windows-msvc`), macOS (`aarch64` & `x86_64`), Linux (`x86_64` & `aarch64` musl), and Android ARM64 (`aarch64-linux-android`).
- **Docs & Visual Benchmarks**: Added `docs/benchmarks.png`, `docs/mug.png`, `docs/lamp.png`, `docs/csg_showcase.png`, Mermaid architecture diagram, and honest iOS CLI support note.

## [0.1.0] - 2026-12-19

Initial zero-dependency pure-Rust monorepo launch (`515 KB` Android ARM64 binary, `core`, `lang`, `render`, `rig`, `mcp`, `cli`).
