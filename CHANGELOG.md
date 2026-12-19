# Changelog

## [0.3.0] - 2026-12-19

Implemented & verified recommended next features on Android ARM64 (`598 KB` binary, `8/8` tests, `0` warnings):

- **Post-CSG Vertex Welding** (`weld_vertices`): cuts CSG cutout mesh from `392 verts / 114 shells` to `92 verts / 1 shell` while keeping exact volume.
- **Crease-Angle Smooth Shading** (`smooth(crease_deg)`): sharp beveled edges stay crisp while curved faces blend smoothly in GLB & renders.
- **4-Wide ARM NEON AABB Packet** (`aabb_hit4_simd`): `0.180 ms` for 40,000 ray-box checks (~222M tests/sec on Cortex-A520).
- **2-Pass A-Trous Wavelet Denoiser + Soft Bloom** (`bloom=0.22`): cleaner path-traced images at low sample counts.
- **ISO 10303-21 `.step` AP214 CAD Export** (`35.9 ms`, `328 KB`) + **Three.js / Remotion `.json` manifest**.
- **Direct `ffmpeg` `.mp4` Pipe** (`--out clip.mp4`): `12` frames H.264 MP4 in `2.40 s`.
- **FABRIK Inverse Kinematics Solver** in `pocket3d-rig` + MCP tool `pocket3d_ik_solve` (error `0.000001`).
- **5-Tool MCP Server + Multi-Agent Setup Guide** (`docs/MCP_SETUP.md` for Claude Code, OpenAI Codex, Gemini CLI, Cursor, Antigravity, VS Code).
- **Cross-Engine Benchmark Runner** (`bench/compare.py`).

## [0.2.0] - 2026-12-19

Phase 2 release — CSG booleans, smooth shading, procedural shaders, denoising, ARM NEON SIMD, and white-theme benchmarks.

## [0.1.0] - 2026-12-19

Initial zero-dependency pure-Rust monorepo launch (`515 KB` Android ARM64 binary).
