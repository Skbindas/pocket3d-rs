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

![pocket3d-rs v0.4.1 Summary Benchmarks](docs/summary.svg)

</div>

---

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

## Verified Benchmarks & Engine Comparison

![pocket3d-rs v0.4.1 Detailed Benchmark Report](docs/benchmarks.svg)

*(Vector SVGs scale crisply at any zoom level; 3× Retina PNGs are also included at [`docs/summary.png`](docs/summary.png) `3360×3030` and [`docs/benchmarks.png`](docs/benchmarks.png) `3600×2448`.)*

All `pocket3d-rs` measurements are **real multi-run medians** saved in [`docs/benchmark_results.json`](docs/benchmark_results.json) (Android ARM64 Cortex-A520, `8` logical CPUs, `rustc 1.100.1`, `-C target-feature=+neon`, fat LTO, stripped, **true C `wait4` peak RSS `5.02 MB`**).

### Side-by-Side Comparison

| Metric | **`pocket3d-rs` v0.2.0** | Bob (Rattle)* | Sculta 0.4.8* | Blender 4.0.2* |
|---|---:|---:|---:|---:|
| **Eval + GLB Export (kernel)** | **4.64 ms** *(best 2.62 ms)* | 2.89 ms *(whole)* | 5.81 ms *(whole)* | 637 ms *(whole)* |
| **Eval + GLB Export (full CLI)** | **20.3 ms** *(best 13.8 ms)* | 2.89 ms | 5.81 ms | 637 ms |
| **Cold Start** | **18.4 ms** *(best 10.8 ms)* | 0.97 ms | 1.52 ms | 425 ms |
| **Binary / Install Size** | **541 KB** *(0.53 MB)* | 1.02 MB | 4.06 MB | 616 MB *(149 + 467 libs)* |
| **External Dependencies** | **0** (`std` only) | 0 | Rust crates | Heavy C/Python stack |
| **License** | **MIT** | MIT | GPL-3.0 | GPL-2.0+ |
| **CSG Booleans** | BSP (`add` / `cut` / `intersect`) | Yes | Yes | Yes |
| **Built-in Path Tracer** | Multi-core BVH + Denoise | Yes | Studio raster | Cycles / EEVEE |
| **Built-in MCP Server** | Stdio JSON-RPC 2.0 | CLI spec | Separate crate | Add-on required |
| **Native Android ARM64** | **Yes (541 KB)** | No *(x86-64 only)* | Prebuilt musl | No |
| **Windows / Linux / macOS** | **Yes** | Docker / WSL (Win/Mac) | Yes | Yes |

### Relative Comparisons

- **vs Blender 4.0.2\*:** **31.4× faster** full CLI process (**137× faster** kernel), **23.1× faster** cold start, **1,166× smaller** footprint.
- **vs Sculta 0.4.8\*:** **1.25× faster** kernel on a mobile A520 CPU, **7.7× smaller** binary, permissive **MIT** license.
- **vs Bob (Rattle)\*:** **1.9× smaller** binary, runs **natively on Android ARM64, Windows, Linux & macOS** (Bob's Rattle compiler only emits x86-64 Linux binaries). Best mobile kernel run (`2.62 ms`) is comparable to Bob's x86-64 Linux run (`2.89 ms`).

### Local Android ARM64 Kernel Breakdown (5-Run Medians)

| Operation | Median | Best Run | Notes |
|---|---:|---:|---|
| Scene eval (5 parts, 2,322 tris) | **2.11 ms** | 0.92 ms | Parsing, transforms, smooth normals, AABBs |
| BSP CSG `cut` (`box \ box`) | **0.48 ms** | 0.18 ms | 60 triangles, exact volume verified |
| `bevel_box` chamfered solid | **0.024 ms** | 0.013 ms | Watertight 8-corner chamfered prism |
| Binary GLB 2.0 export | **2.53 ms** | 1.70 ms | `198,816 bytes` (PBR + smooth normals) |
| Cold start (`--version`, 10 runs) | **18.4 ms** | 10.8 ms | Android Bionic dynamic linker + wakeup |
| Multi-core path trace + denoise | **430 ms** | 415 ms | `320×180`, 8 spp, `std::thread::scope` |
| Full `mug.pipe` (`640×360`, 28 spp) | **6.30 s** | 6.21 s | Smooth normals + wood/marble + bilateral denoise |
| 12-frame orbit animation (`orbit.pipe`) | **1.88 s** | — | `orbit.y4m` → `ffmpeg` H.264 `orbit.mp4` (`51 KB`) |

> **Methodology & fairness note:** Upstream values for Bob, Sculta 0.4.8, and Blender 4.0.2 come from Bob's published benchmark table (`bench/results/BLENDER.md`, 4-core x86-64 Linux VM, 31-part geometric mean). `pocket3d-rs` values were measured on a stock Android ARM64 Cortex-A520 phone (5-part, 2,322-triangle scene with dynamic mobile CPU frequency scaling). Cross-device numbers indicate order-of-magnitude speed and footprint — not an identical same-machine harness run.

### True Same-Machine 3-Way Benchmark: `pocket3d-rs` vs `Bob v0.1.10` vs `Sculta v0.4.7`

Ran all three **official SHA256-verified binaries** on the **exact same laptop** (`MSI Thin GF63 12UC`, `Intel Core i5-12450H`, 12 logical CPUs, WSL2 `Ubuntu-24.04` Linux x86_64, 1 warmup + 5 interleaved runs, Peak RSS via `/usr/bin/time -f '%M'`). Raw JSON: [`docs/three_way_same_machine_bench.json`](docs/three_way_same_machine_bench.json). *(Bob & Sculta were permanently deleted from disk immediately after benchmarking.)*

![Same-Machine 3-Way Benchmark Chart](docs/three_way_benchmark.png)

![Actual Same-Machine Renders Comparison](docs/three_way_renders.png)

![Animated 3-Way Benchmark Race](docs/three_way_benchmark.gif)

*(Vector SVG: [`docs/three_way_benchmark.svg`](docs/three_way_benchmark.svg) · H.264 MP4 Video: [`docs/three_way_benchmark.mp4`](docs/three_way_benchmark.mp4) `960×540`, `123.6 KB`, `10.8 s`)*

| Metric (WSL2 Linux x86_64, identical hardware) | **`pocket3d v0.4.1`** | `Bob v0.1.10` | `Sculta v0.4.7` | Winner |
|---|---:|---:|---:|---|
| **Single binary size** | **837.9 KB** *(Win: **567.5 KB**)* | 1.06 MB *(no Win bin)* | 3.92 MB *(Win: 4.52 MB)* | **`pocket3d`** |
| **Cold start (`--version`, 10 runs)** | 3.68 ms *(0.38 MB RSS)* | **2.82 ms** *(0.25 MB)* | 3.60 ms *(0.62 MB)* | `Bob` |
| **`csg_block` (bevel box \ cyl → GLB)** | 13.21 ms *(1.88 MB RSS)* | **5.14 ms** *(1.38 MB)* | 8.23 ms *(3.12 MB, 6 KB GLB)* | `Bob` |
| **`desk_scene` (5 parts → GLB)** | **9.14 ms (1.00 MB RSS)** | 14.85 ms *(2.38 MB)* | 22.44 ms *(3.23 MB)* | **`pocket3d` (1.62× vs Bob, 2.46× vs Sculta)** |
| **Path trace `320×180 @ 8 spp`** | **187.45 ms (2.00 MB RSS)** | 260.23 ms *(12.97 MB)* | *raster only* | **`pocket3d` (1.39× faster, 6.5× less RAM)** |
| **Path trace `640×360 @ 16 spp`** | **1427.7 ms (2.67 MB RSS)** | 1690.4 ms *(41.75 MB)* | *raster only* | **`pocket3d` (1.18× faster, 15.6× less RAM)** |
| **Path trace `1280×720 @ 4 spp`** | **1369.0 ms (10.70 MB RSS)** | 2244.7 ms *(159.87 MB)* | *raster only* | **`pocket3d` (1.64× faster, 14.9× less RAM)** |
| **Raster preview (`512×512 iso`)** | *path tracer* | *path tracer* | 30.89 ms *(5.73 MB)* | *(different renderer type)* |

**Native Windows 11 x86_64 (`pocket3d.exe` `cf9b085` vs `sculta.exe` `v0.4.7`, Bob has no Windows binary):**
- Binary size: **`567.5 KB`** (`pocket3d.exe`) vs **`4.52 MB`** (`sculta.exe`) — **`8.15×` smaller**
- `desk_scene` → GLB: **`34.09 ms`** (`4.70 MB` WS) vs `39.54 ms` (`5.52 MB` WS) — **`pocket3d` faster & lighter**
- `csg_block` → GLB: `42.83 ms` (`5.31 MB` WS) vs **`33.96 ms`** (`5.62 MB` WS) — `Sculta` faster on single CSG cut

**BSP CSG Boolean Optimization (`docs/csg_opt_ab_bench.json`, interleaved 7-run A/B on Windows `i5-12450H`):**
Removed the redundant full BSP tree rebuild used only to flip polygons in `csg_subtract` / `csg_intersect` (replaced with an `O(n)` `p.flip()` loop), switched `BspNode::build` / `clip_polygons` to move ownership instead of cloning polygons, added a 16-entry stack buffer for vertex classification in `split_polygon_owned`, replaced SipHash with a deterministic `FxHasher` in `weld_vertices`, and added AABB non-overlap early-out paths in `csg_subtract` / `csg_intersect`:
- **`csg_block` (bevel box \ 32-seg cyl → GLB):** `7.004 ms` → **`2.856 ms`** *(best **`1.634 ms`**, **`2.45×` faster, `-59.2%`, won `6/7`**, exact `V=34, F=64, vol=2.126528, WT=true`)*
- **`csg_showcase.pipe` (eval + GLB):** `2.990 ms` → **`2.142 ms`** *(best **`1.339 ms`**, **`1.40×` faster, `-28.4%`, won `7/7`**, exact `vol=1.633158`)*
- **`csg_cut` kernel (`pocket3d bench`):** `0.152 ms` → **`0.083 ms`** *(best **`0.081 ms`**, **`1.83×` faster, `-45.4%`, won `7/7`**)*
*(Earlier `b6c6147` without `FxHasher` measured `5.433 → 2.042 ms` / `2.66×` on `csg_block` and `0.160 → 0.091 ms` / `1.76×` on `csg_cut`.)*

---

### Windows Laptop vs Android ARM64 & Bit-Exact Optimization A/B (`v0.4.2`)

![pocket3d-rs Mobile vs Laptop & Bit-Exact Optimization A/B](docs/mobile_vs_laptop.png)

*(Vector SVG also included at [`docs/mobile_vs_laptop.svg`](docs/mobile_vs_laptop.svg). Raw verified JSONs: [`docs/windows_laptop_bench.json`](docs/windows_laptop_bench.json) baseline, [`docs/windows_ab_opt_bench.json`](docs/windows_ab_opt_bench.json) interleaved A/B + optimized runs, [`docs/v041_720p_1080p_bench.json`](docs/v041_720p_1080p_bench.json) SM8650 reference.)*

Measured on **MSI Thin GF63 12UC** (`Intel Core i5-12450H`, 8 cores / 12 logical CPUs, 15.71 GiB RAM, `NVIDIA GeForce RTX 3050 Laptop GPU 4 GB` + `Intel UHD Graphics`, Windows 11 Home 64-bit, `rustc 1.96.0`, fat LTO stripped, **AC plugged in / Balanced plan**).

> **Honest GPU status:** `pocket3d-rs` path tracing runs **100% on multi-core CPU** (`std::thread::scope`, ARM NEON on `aarch64`, **SSE2** on `x86_64` — no CUDA/Vulkan/WebGPU ray-tracing backend yet). The **RTX 3050 Laptop GPU** and **Intel UHD iGPU** are exercised only for **FFmpeg 9.0.2 hardware H.264 video encoding** (`h264_nvenc` / `h264_qsv`).

- **Optimized release binary (`pocket3d.exe`):** **`567.5 KB`** (`581,120 bytes`, `0.554 MB`) — **9/9 unit tests passed** (incl. SSE2 `aabb_hit4_simd` parity test)
- **Peak Working Set RAM (`GetProcessMemoryInfo`):** **`4.68–4.78 MB`** (`eval` + GLB), **`7.60 MB`** (`mug.pipe` 640×360 @ 28 spp), **`15.40 MB`** (720p), **`28.57 MB`** (1080p), **`29.80 MB`** (`video-bench`)
- **What we optimized (0 external deps, 100.000% bit-exact `PSNR = ∞ dB`):**
  1. Pure-std **`x86_64` SSE2** `aabb_hit4_simd` (`0.056 ms` / 40k ray-box tests ≈ **714M tests/sec**, with `black_box` benchmark fix so LLVM cannot constant-fold it to `0.0 ms`).
  2. **Front-to-back `Bvh::intersect`** using `hit_aabb_dist` (`tmin` early culling before child pop).
  3. **Dynamic work-stealing row queue** (`Mutex<Vec<(usize, &mut [u8])>>`, 4-row chunks) eliminating P/E-core and big.LITTLE stragglers.
  4. **Clamp-free interior row fast path** in `atrous_denoise` + smart small-frame thread capping in `atrous_denoise` / `apply_bloom`.

**Interleaved 5-Run A/B on Laptop (`v0.4.1` Base vs Optimized — `15/15` rounds won, `100.000%` bit-exact):**

| Workload | `v0.4.1` Base (Median) | **Optimized (Median)** | Best Run | Speedup (Rounds Won) | Pixel Parity |
|---|---:|---:|---:|---:|---:|
| **`mug.pipe` (`640×360`, 28 spp)** | 2222.2 ms | **1429.0 ms** | **1338.7 ms** | **1.55× (`-35.7%`, 5/5)** | `100.000%` (`∞ dB`) |
| **`bounce.pipe` 720p (`1280×720`, 4 spp)** | 577.8 ms | **416.7 ms** | **411.1 ms** | **1.39× (`-27.9%`, 5/5)** | `100.000%` (`∞ dB`) |
| **`bounce.pipe` 1080p (`1920×1080`, 4 spp)** | 1317.7 ms | **946.7 ms** | **911.0 ms** | **1.39× (`-28.2%`, 5/5)** | `100.000%` (`∞ dB`) |
| **`aabb_hit4_simd` (40k ray-box checks)** | *(folded `0.0`)* | **0.056 ms** | **0.053 ms** | ~714M tests/sec (real SSE2) | unit-tested exact |

**`pocket3d video-bench` — Laptop Optimized vs Laptop Base vs Android SM8650:**

| Resolution & Samples | **Laptop Opt (`x86_64 SSE2`)** | Laptop Base (`v0.4.1`) | Android SM8650 (`v0.4.1 NEON`) | Opt vs SM8650 |
|---|---:|---:|---:|---:|
| `320×180 @ 4 spp` (12f) | **38.1 ms/f (26.23 FPS)** | 134.2 ms/f (7.45 FPS) | 66.0 ms/f (15.16 FPS) | **1.73× faster** |
| `640×360 @ 4 spp` (8f) | **112.3 ms/f (8.91 FPS)** | 406.7 ms/f (2.46 FPS) | 218.8 ms/f (4.57 FPS) | **1.95× faster** |
| `1280×720 @ 2 spp` (4f) | **244.9 ms/f (4.08 FPS)** | 828.5 ms/f (1.21 FPS) | 446.2 ms/f (2.24 FPS) | **1.82× faster** |
| `1280×720 @ 4 spp` (4f) | **427.1 ms/f (2.34 FPS)** | 1527.1 ms/f (0.65 FPS) | 782.1 ms/f (1.28 FPS) | **1.83× faster** |
| `1920×1080 @ 2 spp` (3f) | **535.0 ms/f (1.87 FPS)** | 1877.2 ms/f (0.53 FPS) | 1669.8 ms/f (0.60 FPS)* | **3.12× faster** |
| `1920×1080 @ 4 spp` (3f) | **893.1 ms/f (1.12 FPS)** | 3427.0 ms/f (0.29 FPS)* | 1772.9 ms/f (0.56 FPS)† | **1.99× faster** |

*(`*` thermal-throttled tail of continuous run; `†` SM8650 cool 5-run A/B median.)*

**Baseline Laptop Core Metrics (`v0.4.1`, [`docs/windows_laptop_bench.json`](docs/windows_laptop_bench.json)):**
- Cold start (`--version`, 10 runs): **14.40 ms** *(best 7.70 ms)* vs Android `17.3–18.4 ms`
- Kernel `eval` / `csg_cut` / `bevel_box`: **0.341 ms** / **0.142 ms** / **0.004 ms** (SM8650: `0.723` / `0.201` / `0.005 ms`)
- GLB export: **3.530 ms** *(best 2.258 ms)* | STEP AP214: **43.02 ms** | Full CLI `eval`+GLB (`mug`/`lamp`/`csg`): **39.5 / 25.8 / 36.6 ms**

**Hardware Video Encoding — CPU vs RTX 3050 GPU vs Intel UHD iGPU (`bounce.pipe`, 24f Y4M, 5-run medians, FFmpeg 9.0.2):**

| Encoder | `640×360` 24f Median | Size | `1280×720` 24f Median | Size | Status |
|---|---:|---:|---:|---:|---|
| **`libx264` (CPU)** | **597.2 ms** *(min 540.8)* | 585.6 KB | 1994.6 ms *(min 1913.2)* | 3220.9 KB | verified |
| **`h264_nvenc` (RTX 3050 GPU)** | 662.4 ms *(min 588.5)* | 576.2 KB | **1636.2 ms** *(min **931.2**)* | 660.0 KB | verified *(default VBR bitrate)* |
| **`h264_qsv` (Intel UHD iGPU)** | 1689.7 ms *(min 1437.1)* | 487.7 KB | 2369.1 ms *(min 2275.4)* | 3036.8 KB | verified |
| **`h264_vulkan` (Vulkan)** | — | — | — | — | failed *(0 packets written on Windows driver)* |

**Latest Published Online Upstream Reference (not installed locally — cross-machine reference only):**
- **Source:** [`Bndrwe/bob` `bench/results/BLENDER.md`](https://github.com/Bndrwe/bob/blob/main/bench/results/BLENDER.md) (checked `2026-12-19`, 4-core Xeon @ 2.10 GHz Linux VM, 32 tasks):
  - **Bob `0.1.7`:** `1.08 MB` binary, `0.95 ms` cold start, `183.5×` faster wall / `22.8×` faster modeling vs Blender `4.0.2` (`112.4×` lower peak RSS)
  - **Sculta `0.4.8-dev`:** `4.06 MB` binary (+ `3.50 MB` shared libs), `1.67 ms` cold start
  - **Blender `4.0.2`:** `79.15 MB` exe + `69.90 MB` data + `466.48 MB` linked libs (`~616 MB` total), `413.2 ms` cold start, `196.1 MB` cold-start peak RSS
- **Blender OpenData Cycles reference (separate Cycles benchmark, not comparable to `pocket3d` ms/f):** `Intel Core i5-12450H` CPU ≈ **200–350** samples/min vs `RTX 3050 Laptop` OptiX ≈ **1,150–1,350** samples/min — showing why adding an optional Vulkan/CUDA GPU backend is the biggest future speedup opportunity for `pocket3d-rs`.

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
