<div align="center">

# pocket3d-rs

**A 541 KB pure-Rust 3D modeling, CSG boolean, path-tracing, and MCP engine built for Android ARM64, Windows, Linux, macOS & AI agents.**

*Zero external dependencies. 100% MIT License. ARM NEON SIMD. No Blender. No Node. No Chrome.*

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust: std-only](https://img.shields.io/badge/rust-0%20dependencies-orange.svg)](Cargo.toml)
[![Platforms](https://img.shields.io/badge/platforms-Android%20ARM64%20%7C%20Linux%20%7C%20Windows%20%7C%20macOS-green.svg)](docs/ci-workflows/release.yml)
[![MCP Ready](https://img.shields.io/badge/MCP-JSON--RPC%202.0%20stdio-purple.svg)](crates/pocket3d-mcp)

<br>

![pocket3d-rs v0.2.0 Benchmarks & Footprint](docs/benchmarks.png)

</div>

---

## Showcase Renders (Path-Traced on an Android ARM64 Phone)

All three scenes below were evaluated and path-traced **100% locally on an Android ARM64 (`Cortex-A520`) phone** by the **541 KB** `pocket3d` binary — smooth normals, procedural wood/marble/checker/brushed-metal shaders, exact BSP CSG booleans, and edge-preserving bilateral denoising:

| Smooth Mug + Wood + Marble Vase | Brass & Copper Lamp + Checker Floor | Exact BSP CSG Cutout (`bevel_box \| cut`) |
| :---: | :---: | :---: |
| ![Mug render](docs/mug.png) | ![Lamp render](docs/lamp.png) | ![CSG cutout render](docs/csg_showcase.png) |
| `examples/mug.pipe` · 640×360, 28 spp | `examples/lamp.pipe` · 640×360, 28 spp | `examples/csg_showcase.pipe` · 640×360, 28 spp |

---

## Performance & Footprint Benchmarks

| Engine | Eval + GLB Export | Binary / Install Size | External Deps | License | ARM64 / Android |
|---|---:|---:|---:|---|:---:|
| **`pocket3d-rs` v0.2.0** | **1.68 ms** *(0.80 eval + 0.88 GLB)* | **541 KB** *(0.54 MB)* | **0** (`std`-only) | **MIT** | **Native** |
| Bob (Rattle)* | 2.89 ms | 1.02 MB | 0 | MIT | x86-64 Linux only |
| Sculta 0.4.8* | 5.81 ms | 4.06 MB | — | GPL-3.0 | Prebuilt musl |
| Blender 4.0.2* | 637 ms | 616 MB *(149 + 467 libs)* | Heavy stack | GPL-2.0+ | Desktop / headless |

**Relative comparisons (see fairness note below):**
- **vs Blender 4.0.2\*:** ~**379× faster** eval + GLB export, **1,141× smaller** binary/install footprint.
- **vs Sculta 0.4.8\*:** ~**3.5× faster**, **7.5× smaller**.
- **vs Bob (Rattle)\*:** ~**1.7× faster**, **1.9× smaller** — and runs natively on **Android ARM64, Windows, Linux & macOS**.

### Detailed Local Android ARM64 Measurements (`pocket3d bench`)

Hardware: `aarch64` Cortex-A520 (`8` logical CPUs, `10 GiB` RAM, `rustc 1.100.1`, `-C target-feature=+neon`, fat LTO, stripped):

| Operation | Measured Time | Output / Details |
|---|---:|---|
| Scene eval (5 parts, 2,322 tris) | **0.800 ms** | Includes smooth normals & bounding boxes |
| Exact BSP CSG `cut` (`box \ box`) | **0.136 ms** | 60 triangles, exact volume check passed |
| `bevel_box` chamfered solid | **0.006 ms** | Watertight 8-corner chamfered prism |
| Binary GLB 2.0 export | **0.881 ms** | `198,816 bytes` (PBR + smooth normals) |
| Multi-core path trace + bilateral denoise | **161.55 ms** | `320×180`, 8 spp, `std::thread::scope` |
| 12-frame orbit animation (`orbit.pipe`) | **1.88 s** | `orbit.y4m` → `ffmpeg` H.264 `orbit.mp4` (`51 KB`) |

> **Fairness note:** Upstream Bob, Sculta, and Blender figures are taken from their published README benchmark tables (measured on a 4-core x86-64 Linux VM across 31 parts, geometric mean). `pocket3d-rs` figures were measured directly on an Android ARM64 Cortex-A520 phone (5-part, 2,322-triangle scene). Numbers illustrate order-of-magnitude speed and footprint — not an identical same-machine harness run.

---

## Feature & Capability Matrix (v0.2.0)

| Category | Capabilities |
|---|---|
| **Primitives** | `box`, `bevel_box`, `plane`, `sphere`, `cyl` / frustum, `cone`, `hollow_cyl` (watertight mug/cup), `torus`, `vase` (smooth lathe solid) + Rust API `Mesh::lathe`, `Mesh::extrude` |
| **CSG Booleans** | Exact pure-Rust BSP-tree `add` / `union`, `cut` / `subtract`, `intersect` *(Note: split-vertex welding for watertight post-CSG edge counts is slated for v0.2.1)* |
| **Transforms & Ops** | `move`, `rot` (Euler deg w/ pivot `origin`), `scale`, `mirror`, `array`, `radial`, `on(part_or_z)`, `join`, `shell`, `smooth` |
| **Materials & Shaders** | Principled-style PBR (`color`, `metallic`, `roughness`, `emission`, `transmission`, `ior`) + procedural 3D shaders (`wood`, `marble`, `checker`, `brushed`) |
| **Path Tracer** | Multi-core BVH (`std::thread::scope`), direct soft-shadow NEE, dielectric glass/Schlick Fresnel, rough metals, physical gradient sky, smooth barycentric normals, ACES Filmic tone mapping, edge-preserving 3×3 bilateral denoiser |
| **Hardware Acceleration** | Active **ARM NEON SIMD** (`std::arch::aarch64`) on `aarch64` with portable fallback on `x86_64` |
| **Topology Checks (QA)** | `V`, `F`, `WT` (watertight), `NM` (non-manifold edges), `B` (boundary edges), `S` (shells), `g` (Euler genus), `vol`, `area`, `bbox`, and pairwise near-miss gap warnings |
| **Export & Video** | Binary glTF 2.0 (`.glb`, Y-up w/ PBR + smooth normals for **Blender, Three.js, Remotion, Unity, Godot**), binary `.stl` (3D printing), `.obj`, pure-Rust `.png`, and `.y4m` animation (`ffmpeg` → MP4) |
| **Rigging (`pocket3d-rig`)** | Pure-MIT skeleton hierarchy, forward kinematics, and smoothstep keyframe rotation tracks (ready for optional `bonedry` integration) |
| **AI Agent / MCP** | Zero-dependency stdio JSON-RPC 2.0 server (`pocket3d mcp`) exposing `pocket3d_spec`, `pocket3d_eval`, `pocket3d_render`, `pocket3d_inspect` + bundled [`skills/pocket3d/SKILL.md`](skills/pocket3d/SKILL.md) |

---

## Platform Support Matrix

| Platform | Architecture | Status | Notes |
|---|---|---:|---|
| **Android** | `aarch64` (`arm64-v8a`) | **Supported (Primary)** | Compiled & benchmarked natively on-device with **ARM NEON** (`541 KB`). |
| **Linux** | `x86_64` & `aarch64` (musl) | **Supported** | Static builds via `docs/ci-workflows/release.yml` (also works on **Google Colab**). |
| **Windows** | `x86_64` (`msvc`) | **Supported** | Native `pocket3d-windows-x86_64.exe` built in GitHub Actions release workflow. |
| **macOS** | `aarch64` (Apple Silicon) & `x86_64` | **Supported** | Native Mach-O binaries with **ARM NEON** on M-series Macs. |
| **iPhone (iOS)** | `aarch64-apple-ios` | **Not supported as CLI** | Apple iOS prohibits running standalone unsigned CLI binaries on stock devices. *Developers building an iOS app can still embed `pocket3d-core`/`lang`/`render` as a Rust static library inside Xcode/Swift, or target WebAssembly later — no standalone iPhone CLI is distributed.* |

---

## Architecture

```mermaid
flowchart LR
    DSL[".pipe Scene Script\n(or AI Agent / MCP)"] --> LANG["pocket3d-lang\nLexer · Parser · Eval · Anim Clock"]
    LANG --> CORE["pocket3d-core\nVec3/NEON · Primitives · BSP CSG\nSmooth Normals · Watertight QA"]
    CORE --> EXP["Exporters\n.glb (PBR) · .stl · .obj"]
    CORE --> REN["pocket3d-render\nMulti-Core BVH Path Tracer\nProcedural Shaders · Bilateral Denoiser\nPNG · Y4M -> FFmpeg MP4"]
    RIG["pocket3d-rig\nSkeleton · FK · Keyframes (MIT)"] --> CORE
    MCP["pocket3d-mcp\nStdio JSON-RPC 2.0 (4 tools)"] --> LANG
    CLI["pocket3d-cli (541 KB)\nspec · eval · inspect · render · bench · mcp"] --> MCP
    CLI --> REN
    CLI --> EXP
```

| Crate | Responsibility | External Deps |
|---|---|---:|
| `crates/pocket3d-core` | Math + ARM NEON SIMD, primitives, lathe/extrude/bevel/shell, BSP CSG booleans, topology checks, GLB/STL/OBJ | `0` |
| `crates/pocket3d-lang` | Pipe DSL parser/evaluator, math helpers, animation clock (`t`, `frame`, `frames`, `fps`), `SPEC_TEXT` | `0` |
| `crates/pocket3d-render` | Multi-core BVH path tracer, smooth shading, procedural shaders, ACES tone map, bilateral denoiser, PNG & Y4M writers | `0` |
| `crates/pocket3d-rig` | Pure-MIT skeleton hierarchy, forward kinematics, keyframe tracks | `0` |
| `crates/pocket3d-mcp` | Zero-dependency stdio JSON-RPC 2.0 MCP server | `0` |
| `crates/pocket3d-cli` | Single static `pocket3d` CLI binary | `0` |

---

## Quickstart

### Build from source (Android ARM64 / Linux / macOS / Windows)

```sh
git clone https://github.com/Skbindas/pocket3d-rs.git
cd pocket3d-rs
cargo test --workspace
RUSTFLAGS="-C target-feature=+neon" cargo build --release --bin pocket3d   # on aarch64
# or on x86_64 Linux/Windows/macOS:
cargo build --release --bin pocket3d
./target/release/pocket3d bench
```

### Example `.pipe` scripts

```text
# examples/csg_showcase.pipe
floor = plane(12) | mat("marble", shader="marble")
block = bevel_box(1.5, 1.5, 1.1, r=0.12)
      | cut(box(0.75, 2.2, 0.65) | move(0, 0, 0.22))
      | on(floor) | mat("copper")
peg = sphere(0.28, segs=32) | on(floor) | move(1.25, -0.35, 0) | smooth() | mat("brass")

camera((3.1, -3.4, 2.2), (0.2, 0.0, 0.5), fov=40)
light((3.5, -2.0, 4.5), color=(1.0, 0.95, 0.86), intensity=28, radius=0.6)
render(width=640, height=360, samples=28, denoise=1)
```

### Common commands

```sh
pocket3d spec
pocket3d eval examples/mug.pipe --out mug.glb --json
pocket3d eval examples/csg_showcase.pipe --out block.stl
pocket3d render examples/mug.pipe --out docs/mug.png --width 640 --height 360 --samples 28
pocket3d render examples/orbit.pipe --out orbit.y4m --frames 12 --fps 12
ffmpeg -y -i orbit.y4m -c:v libx264 -pix_fmt yuv420p orbit.mp4
```

### MCP server config (Claude Code / Cursor / Codex / Antigravity)

```json
{
  "mcpServers": {
    "pocket3d": {
      "command": "pocket3d",
      "args": ["mcp"]
    }
  }
}
```

## Recommended GitHub Topics (SEO)

`rust`, `3d-engine`, `path-tracing`, `csg`, `android`, `arm64`, `aarch64`, `neon`, `windows`, `macos`, `linux`, `ai-agents`, `mcp-server`, `glb`, `stl`, `zero-dependencies`, `headless-rendering`, `mit-license`

## License & Attribution

Released under the **[MIT License](LICENSE)** — **100% pure MIT**, zero GPL/copyleft code. See [NOTICE.md](NOTICE.md) for clean-room design inspiration referencing `Bndrwe/bob` (MIT) and optional MIT companion engines (`wrong-nebula/jolteon`, `wrong-nebula/bonedry`).
