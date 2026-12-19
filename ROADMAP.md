# Roadmap — `pocket3d-rs`

`pocket3d-rs` is built in clean, MIT-only milestones targeting **Android ARM64**, **Linux**, **macOS**, and **Windows**.

## Phase 1 — Foundation (v0.1.0, Complete)
- [x] Zero-dependency pure-Rust monorepo workspace (`core`, `lang`, `render`, `rig`, `mcp`, `cli`)
- [x] Watertight primitive library + transform/array/mirror/grounding/join ops
- [x] Machine-readable mesh QA diagnostics (`WT`, `NM`, `B`, `g`, `vol`, `bbox`, near-miss gap warnings)
- [x] Pipe DSL parser/evaluator + animation clock (`t`, `frame`, `frames`, `fps`)
- [x] Binary GLB 2.0 (PBR materials + normals + node hierarchy), STL, and OBJ exporters
- [x] Multi-core BVH path tracer (`std::thread::scope`) + physical sky + ACES tone map + PNG & Y4M output
- [x] Stdio JSON-RPC 2.0 MCP server (`pocket3d mcp`)
- [x] AI Agent skill (`skills/pocket3d/SKILL.md`)

## Phase 2 — Exact CSG & Modeling Power (v0.2.0)
- [ ] Exact manifold BSP / triangle-clipping CSG booleans (`add`, `cut`, `intersect`) with robust predicates
- [ ] Semantic edge/face selectors (`top`, `sides`, `vertical`, `top_rim`, `bottom_rim`)
- [ ] Edge `bevel` / chamfer, `shell` / solidify, `lathe`, `extrude`, `loft`, and Catmull-Clark `subsurf`
- [ ] Procedural shaders (wood planks, marble, brick, brushed metal, wear/noise, Voronoi)
- [ ] ISO 10303-21 `.step` AP214 CAD export (optional feature)

## Phase 3 — ARM64 SIMD & GPU Acceleration (v0.3.0)
- [ ] ARM NEON (`aarch64`) 4-wide packet BVH ray-AABB and ray-triangle intersection (`std::arch::aarch64`)
- [ ] Optional `x86_64` AVX2/SSE4.1 packet ray traversal
- [ ] Edge-preserving spatial denoiser + depth of field + bloom + HDRI equirectangular environment maps
- [ ] Optional feature-gated **Vulkan Compute** backend for Android/Linux GPU path tracing (10–50× faster)
- [ ] Optional `jolteon` (MIT) backend adapter behind `--features jolteon`

## Phase 4 — Character Rigging, Video & Web (v0.4.0)
- [ ] Full skeletal skinning, IK (FABRIK / 2-bone analytic), and procedural walk/idle/gesture clips in `pocket3d-rig`
- [ ] Optional `bonedry` (MIT) adapter behind `--features bonedry`
- [ ] Direct `ffmpeg` MP4 pipe & Three.js / Remotion scene manifest export
- [ ] WASM target (`wasm32-unknown-unknown`) for live browser preview
