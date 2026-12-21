<div align="center">

# pocket3d-rs

**A 632 KB pure-Rust 3D modeling, BSP CSG, STEP CAD, keyframed animation, 720p/1080p video rendering, and 5-tool MCP engine for Android ARM64, Windows, Linux, macOS & AI agents.**

*Zero external dependencies. 100% MIT License. ARM NEON SIMD. No Blender. No Node. No Chrome.*

[![License: MIT](https://img.shields.io/badge/license-MIT-1a7f37.svg)](LICENSE)
[![Rust: std-only](https://img.shields.io/badge/rust-0%20dependencies-0969da.svg)](Cargo.toml)
[![Binary: 567.5 KB Win / 632 KB Android](https://img.shields.io/badge/binary-567.5%20KB%20(win)%20%7C%20632%20KB%20(android)-1a7f37.svg)](https://github.com/Skbindas/pocket3d-rs/releases/tag/v0.4.2)
[![Platforms](https://img.shields.io/badge/platforms-Android%20%7C%20Windows%20%7C%20Linux%20%7C%20macOS-1f2328.svg)](#platform-support-matrix)
[![MCP Ready](https://img.shields.io/badge/MCP-5%20tools%20(Claude%2FCodex%2FGemini)-8250df.svg)](docs/MCP_SETUP.md)

<br>



</div>

---

## RTX 3050 laptop benchmark · 21 December 2026

The 12-frame orbit took 15.13 s to render on the CPU at 1280 × 720. Encoding that sequence with FFmpeg and NVIDIA NVENC took a median 1.242 s across five runs. All five files decoded to 12 H.264 frames.

[Method and raw measurements](docs/rtx3050/README.md) · [Build instructions and tutorials](https://elnavix.online/products/rust/pocket3d-rs/)

## Overview

**`pocket3d-rs`** is a clean-room, **100% MIT-licensed pure-Rust** 3D engine engineered to run identically on **Android ARM64 phones**, **Windows**, **Linux**, and **macOS** — without shipping a 600 MB desktop suite, Node.js runtime, or headless browser.

AI agents write a compact declarative `.pipe` script (or call the built-in stdio MCP server), verify every part's topology automatically (watertightness, non-manifold edges, genus, volume, near-miss gaps), export PBR `.glb` / `.stl` / `.obj` assets in milliseconds, or path-trace shaded PNG / Y4M animations across all CPU cores.

## Showcase Renders (100% Local on Android ARM64)

Every image below was evaluated and path-traced on a stock **Android ARM64 (`Cortex-A520`) phone** by the **541 KB** `pocket3d` binary — using smooth vertex normals, procedural shaders (`wood`, `marble`, `checker`, `brushed`), exact BSP CSG booleans, and an edge-preserving bilateral denoiser:

| Ceramic Mug · Brass Sphere · Walnut · Marble Vase | Brass & Copper Desk Lamp · Checker Floor | Exact BSP CSG Cutout (`bevel_box \| cut`) |
| :---: | :---: | :---: |
| ![Mug render](docs/mug.png) | ![Lamp render](docs/lamp.png) | ![CSG cutout render](docs/csg_showcase.png) |
| `examples/mug.pipe` · 640×360, 28 spp | `examples/lamp.pipe` · 640×360, 28 spp | `examples/csg_showcase.pipe` · 640×360, 28 spp |

---

## Capabilities & Technical Power (v0.2.0)

| Domain | Included Today |
|---|---|
| **Geometry & Primitives** | `box`, `bevel_box`, `plane`, `sphere`, `cyl` / frustum, `cone`, `hollow_cyl` (watertight cup/mug), `torus`, `vase` (smooth lathe solid) + Rust API `Mesh::lathe`, `Mesh::extrude` |
| **CSG Booleans** | Pure-Rust BSP-tree `add` / `union`, `cut` / `subtract`, `intersect` (volume-verified by unit tests) |
| **Modeling & Transform Ops** | `move`, `rot` (Euler deg w/ pivot `origin`), `scale`, `mirror`, `array`, `radial`, `on(part_or_z)`, `join`, `shell`, `smooth` |
| **PBR Materials & Shaders** | `color`, `metallic`, `roughness`, `emission`, `transmission`, `ior` + 3D procedural shaders (`wood`, `marble`, `checker`, `brushed`) |
| **Path-Tracing Renderer** | Multi-core BVH (`std::thread::scope`), next-event soft shadows, Schlick dielectric glass, rough metals, physical sky dome, smooth barycentric normals, ACES Filmic tone map, 3×3 edge-preserving bilateral denoiser |
| **SIMD & Concurrency** | Hardware **ARM NEON SIMD** (`aarch64`) + **x86_64 SSE2 SIMD** (`aabb_hit4_simd`) + dynamic work-stealing `std::thread::scope` |
| **Topological QA** | Machine-readable `V`, `F`, `WT` (watertight), `NM` (non-manifold edges), `B` (boundary edges), `S` (shells), `g` (Euler genus), `vol`, `area`, `bbox`, and pairwise near-miss gap warnings |
| **Export & Animation** | Binary glTF 2.0 (`.glb`, Y-up PBR + smooth normals for **Blender, Three.js, Remotion, Unity, Godot**), binary `.stl` (3D printing), `.obj`, pure-Rust `.png`, and `.y4m` animation (`ffmpeg` → MP4) |
| **Rigging (`pocket3d-rig`)** | Pure-MIT skeleton hierarchy, forward kinematics, and smoothstep keyframe rotation tracks |
| **AI Agent / MCP** | Zero-dependency stdio JSON-RPC 2.0 server (`pocket3d mcp`) + bundled [`skills/pocket3d/SKILL.md`](skills/pocket3d/SKILL.md) |

---

## Architecture

```mermaid
flowchart LR
    DSL[".pipe Scene Script\n(or AI Agent / MCP)"] --> LANG["pocket3d-lang\nLexer · Parser · Eval · Anim Clock"]
    LANG --> CORE["pocket3d-core\nVec3/NEON · Primitives · BSP CSG\nSmooth Normals · Watertight QA"]
    CORE --> EXP["Exporters\n.glb (PBR) · .stl · .obj"]
    CORE --> REN["pocket3d-render\nMulti-Core BVH Path Tracer\nProcedural Shaders · Bilateral Denoiser\nPNG · Y4M -> FFmpeg MP4"]
    RIG["pocket3d-rig\nSkeleton · FK · Keyframes (MIT)"] --> CORE
    MCP["pocket3d-mcp\nStdio JSON-RPC 2.0 (5 tools)"] --> LANG
    CLI["pocket3d-cli (567.5-632 KB)\nspec · eval · inspect · render · bench · video-bench · mcp"] --> MCP
    CLI --> REN
    CLI --> EXP
```

| Crate | Purpose | External Crates |
|---|---|---:|
| `crates/pocket3d-core` | Math + ARM NEON SIMD, primitives, bevel/lathe/extrude/shell, BSP CSG, topology QA, GLB/STL/OBJ | `0` |
| `crates/pocket3d-lang` | Pipe DSL lexer/parser/evaluator, math helpers, animation clock (`t`, `frame`, `frames`, `fps`), `SPEC_TEXT` | `0` |
| `crates/pocket3d-render` | Multi-core BVH path tracer, smooth normals, procedural shaders, ACES tone map, bilateral denoiser, PNG & Y4M | `0` |
| `crates/pocket3d-rig` | Pure-MIT skeleton hierarchy, forward kinematics, keyframe tracks | `0` |
| `crates/pocket3d-mcp` | Zero-dependency stdio JSON-RPC 2.0 MCP server | `0` |
| `crates/pocket3d-cli` | Single static `pocket3d` CLI binary | `0` |

---

## Platform Support Matrix

| Platform | Architecture | Status | Details |
|---|---|---:|---|
| **Android** | `aarch64` (`arm64-v8a`) | **Supported (Primary)** | Prebuilt `632 KB` binary (`v0.4.1`) with **ARM NEON** (v0.2.0 was `541 KB`). |
| **Linux** | `x86_64` & `aarch64` (musl) | **Supported** | Static builds defined in [`.github/workflows/release.yml`](.github/workflows/release.yml) (works on servers & **Google Colab**). |
| **Windows** | `x86_64` (`msvc`) | **Supported** | Native `pocket3d-windows-x86_64.exe` defined in release workflow. |
| **macOS** | `aarch64` (Apple Silicon) & `x86_64` | **Supported** | Native Mach-O binaries with **ARM NEON** on M-series Macs. |
| **iPhone (iOS)** | `aarch64-apple-ios` | **Not supported as CLI** | Apple iOS blocks running standalone unsigned CLI binaries on stock devices. *Developers building an iOS app can embed the Rust crates as a static library in Xcode/Swift — no standalone iPhone CLI is distributed.* |

---

## Quickstart

```sh
git clone https://github.com/Skbindas/pocket3d-rs.git
cd pocket3d-rs
cargo test --workspace

# Build optimized release binary:
RUSTFLAGS="-C target-feature=+neon" cargo build --release --bin pocket3d   # ARM64 (Android/Linux/Apple Silicon)
# or:
cargo build --release --bin pocket3d                                       # x86_64 (Windows/Linux/macOS)

./target/release/pocket3d bench
```

### Common commands

```sh
pocket3d spec
pocket3d eval examples/mug.pipe --out mug.glb --json
pocket3d eval examples/csg_showcase.pipe --out block.stl
pocket3d render examples/mug.pipe --out mug.png --width 640 --height 360 --samples 28
pocket3d render examples/orbit.pipe --out orbit.y4m --frames 12 --fps 12
ffmpeg -y -i orbit.y4m -c:v libx264 -pix_fmt yuv420p orbit.mp4
```

### MCP Server Quick Setup (Claude Code · OpenAI Codex · Gemini CLI · Cursor · Antigravity)

Full copy-paste setup guide for **all major AI agents**: **[`docs/MCP_SETUP.md`](docs/MCP_SETUP.md)**

```bash
# Claude Code (Anthropic) — 1 command
claude mcp add pocket3d -- /path/to/pocket3d mcp
```

```toml
# OpenAI Codex CLI (~/.codex/config.toml)
[mcp_servers.pocket3d]
command = "pocket3d"
args = ["mcp"]
```

```json
// Gemini CLI (~/.gemini/settings.json) · Cursor · Antigravity · VS Code
{
  "mcpServers": {
    "pocket3d": {
      "command": "pocket3d",
      "args": ["mcp"]
    }
  }
}
```

**5 Tools Exposed:**
- `pocket3d_spec` — Compact v0.3.0 Pipe DSL reference
- `pocket3d_eval` — Eval `.pipe`, check topology, export `.glb`, `.stl`, `.obj`, `.step` (AP214 CAD), or `.json` (Three.js/Remotion manifest)
- `pocket3d_render` — Multi-core BVH path trace + A-Trous denoiser + bloom to `.png`, `.y4m`, or `.mp4` (via `ffmpeg`)
- `pocket3d_inspect` — JSON topology diagnostics (`V`, `F`, `WT`, `NM`, `B`, `S`, `g`, `vol`, `area`, `bbox`, `warnings`)
- `pocket3d_ik_solve` — 2-bone FABRIK inverse-kinematics solver for 3D bone chains

---

## Implemented in v0.3.0 & Next Roadmap

### Completed in v0.4.2 (x86_64 SSE2, Bit-Exact Render Opt, 2.45× CSG Opt & 3-Way Benchmarks)
- **Release tag:** `v0.4.2` — see [`CHANGELOG.md`](CHANGELOG.md) for full details (`9/9` unit tests, `0` new warnings, zero external deps).
- **100% bit-exact path-tracing speedup** (`PSNR = ∞ dB`, `15/15` interleaved rounds won vs `v0.4.1`): `mug.pipe` **`1.55×`**, `720p` **`1.39×`**, `1080p` **`1.39×`**, `video-bench` **`26.23 FPS`** @ 180p / **`1.12 FPS`** @ 1080p 4 spp.
- **BSP CSG optimization** (`docs/csg_opt_ab_bench.json`): `csg_block` **`2.45×`**, `csg_showcase` **`1.40×`**, `csg_cut` kernel **`0.083 ms`** (`1.83×`).
- **True same-machine 3-way benchmarks** vs `Bob v0.1.10` & `Sculta v0.4.7` (`docs/three_way_same_machine_bench.json`, PNG/SVG/GIF/MP4).

### Completed in v0.4.1 (720p & 1080p Optimization — Verified Interleaved 5-Run A/B vs v0.4.0)
- **Interleaved 5-Run A/B (`docs/v041_720p_1080p_bench.json`, `bounce.pipe`, 4 spp, SM8650):**
  - **720p (`1280×720`):** `1051.6 ms` → **`769.4 ms` median** (best **`746.3 ms`**) — **`1.37× faster` (`-26.8%`, won 5/5 rounds)**
  - **1080p (`1920×1080`):** `2496.3 ms` → **`1772.9 ms` median** (best **`1677.7 ms`**) — **`1.41× faster` (`-29.0%`, won 5/5 rounds)**
  - **Visual parity:** **`43.50 dB` PSNR** (`mean_abs_diff = 0.312/255`, `p95 = 1.0/255`) — zero LUT/denoiser artifacts.
- **Full `pocket3d video-bench` (CPU multi-core + A-Trous LUT + `libx264` MP4):**
  - `320×180 @ 4 spp (12f)`: **`66.0 ms/f` (`15.16 FPS`)**, MP4 `144 ms` (`82 KB`) *(was `80.9 ms/f` / `12.36 FPS` in v0.4.0)*
  - `640×360 @ 4 spp (8f)`: **`218.8 ms/f` (`4.57 FPS`)**, MP4 `201 ms` (`190 KB`) *(was `277.7 ms/f` / `3.60 FPS` in v0.4.0)*
  - `1280×720 @ 2 spp (4f)`: **`446.2 ms/f` (`2.24 FPS`)**, MP4 `338 ms` (`534 KB`)
  - `1280×720 @ 4 spp (4f)`: **`782.1 ms/f` (`1.28 FPS`)**, MP4 `223 ms` (`346 KB`)
  - `1920×1080 @ 2 spp (3f)`: **`1669.8 ms/f` (`0.60 FPS`)**, MP4 `627 ms` (`878 KB`) *(throttled tail of continuous 34f mobile run)*
  - `1920×1080 @ 4 spp (3f)`: **`2751.2 ms/f` (`0.36 FPS`)**, MP4 `512 ms` (`575 KB`) *(throttled tail; cool 5-run A/B median was **`1772.9 ms/f`**)*
- **What made it faster (0 external deps, `632 KB` binary, `8/8` tests, `0` warnings):**
  - Multi-core 2-pass A-Trous denoiser with precomputed 512-entry `exp()` LUT + integer RGB diffs
  - `Bvh::occluded` early-out boolean shadow rays + low-throughput (`< 0.04`) diffuse bounce exit
  - `Ray::new_unit` skipping redundant `normalize()` on shadow/bounce rays
  - 1025-entry sRGB LUT eliminating ~6.2M `powf()` calls per 1080p frame + multi-core `apply_bloom`
  - Validated & **kept** early-out slab test in `hit_aabb` (removing early-out regressed both 720p & 1080p in 4/5 rounds)
- **Vector SVG + 3× Retina PNG charts:** Added infinite-resolution `docs/summary.svg` & `docs/benchmarks.svg` plus `3360×3030` / `3600×2448` PNG exports.

### Completed in v0.4.0 (Verified Back-to-Back vs v0.3.0 on Snapdragon 8 Gen 3 / SM8650)
- **DSL Keyframes & Easings:** `key(t0, v0, t1, v1, ...)`, `ease_in`, `ease_out`, `ease_in_out`, `bounce` (`examples/bounce.pipe`).
- **Animated `.glb` Export:** Real glTF 2.0 `animations[]` (`translation` channels) in `5.96 ms` for 24 keyframes — plays natively in Blender, Three.js, Unity & Godot.
- **Temporal Motion Blur:** `--motion-blur N` sub-frame shutter averaging.
- **Direct `--audio` MP4 Muxing:** `--out clip.mp4 --audio track.mp3` produces H.264 + AAC MP4 in one `ffmpeg` pass (`24f`, `184 KB` in `6.93 s`).
- **Video Benchmark (`pocket3d video-bench`):** `320×180 @ 4 spp` = **`12.36 FPS` (`80.9 ms/f`)**, `320×180 @ 8 spp` = **`7.90 FPS`**, `480×270 @ 4 spp` = **`6.14 FPS`**, `640×360 @ 4 spp` = **`3.60 FPS`**.
- **Interleaved 5-Run Verification (`docs/v040_back_to_back.json`):** Zero regressions vs v0.3.0 — `eval` **`-19.7%` (`0.723 ms`)**, `neon_40k` **`-26.8%` (`0.194 ms`)**, `glb` **`-12.4%` (`1.459 ms`)**, `csg_cut` **`-9.0%` (`0.201 ms`)**, `render+AT+bloom` **`-0.7%` (`204.7 ms`)**. Binary **`615 KB`**.
- **Honest CPU vs GPU Status:** Path tracing runs 100% on multi-core CPU + ARM NEON. CPU `libx264` (`640×360`, 24f) encodes in **`323 ms`**. Hardware `h264_mediacodec` / `h264_vulkan` require a non-sandboxed Android gralloc surface (unavailable inside CLI sandbox).

### Completed in v0.3.0 (Verified on Android ARM64)
- **Post-CSG vertex welding** (`weld_vertices`) — reduced CSG cutout from `392 verts / 114 shells` to `92 verts / 1 shell` with exact volume preserved (`1.6332`).
- **Crease-angle smooth shading** (`smooth(45)`) — crisp bevels + silky curved surfaces in both GLB export and path tracer.
- **4-wide ARM NEON ray-AABB packet** (`aabb_hit4_simd`) — `0.180 ms` for 40,000 ray-box tests (~222M tests/sec on A520).
- **2-pass A-Trous wavelet denoiser + soft bloom** (`bloom=0.22`) — `211 ms` at `320×180`, 8 spp.
- **ISO 10303-21 `.step` AP214 CAD export** (`35.9 ms`, `328 KB`) + **Three.js/Remotion `.json` manifest**.
- **Direct `ffmpeg` `.mp4` pipe** (`--out clip.mp4`) — `12` frames H.264 MP4 (`37 KB`) in `2.40 s`.
- **FABRIK IK solver** in `pocket3d-rig` (tested error `0.000001`).
- **Cross-engine benchmark runner** (`python3 bench/compare.py`).

### Planned Next (v0.4.0+)
1. Full manifold T-junction repair for guaranteed `WT=ok` on arbitrary CSG booleans.
2. HDRI equirectangular environment maps & soft area lights + depth of field.
3. Optional Vulkan Compute GPU path-tracing backend (10–50× faster on Android/Linux).
4. Optional MIT adapters for `wrong-nebula/bonedry` & `wrong-nebula/jolteon`, plus WASM browser preview.

---

## GitHub Actions CI

Cross-platform CI (`.github/workflows/ci.yml`) is active and runs `cargo test --workspace`, `cargo build --release --bin pocket3d`, and `pocket3d bench` on both `ubuntu-latest` and `macos-latest` on every push and pull request. Release workflow definitions live in `.github/workflows/release.yml`.

## License & Attribution

Released under the **[MIT License](LICENSE)** — **100% pure MIT**, zero GPL/copyleft code. See [`NOTICE.md`](NOTICE.md) for clean-room design inspiration referencing `Bndrwe/bob` (MIT) and optional MIT companion engines (`wrong-nebula/jolteon`, `wrong-nebula/bonedry`).
