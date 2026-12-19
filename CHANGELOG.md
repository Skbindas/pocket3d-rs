# Changelog

## [0.4.1] - 2026-12-19

720p & 1080p rendering optimization release — **won 10/10 interleaved 5-run A/B rounds vs v0.4.0** (`632 KB` binary, `8/8` tests, `0` warnings, **`43.50 dB` PSNR** parity):

- **720p (`1280×720`, 4 spp, A-Trous):** `1051.6 ms` → **`769.4 ms` median** (best **`746.3 ms`**, **`1.37× faster` / `-26.8%`**).
- **1080p (`1920×1080`, 4 spp, A-Trous):** `2496.3 ms` → **`1772.9 ms` median** (best **`1677.7 ms`**, **`1.41× faster` / `-29.0%`**).
- **`pocket3d video-bench` extended with 720p & 1080p**:
  - `320×180 @ 4 spp`: **`66.0 ms/f` (`15.16 FPS`)**, MP4 `144 ms` (`1.23×` vs v0.4.0)
  - `640×360 @ 4 spp`: **`218.8 ms/f` (`4.57 FPS`)**, MP4 `201 ms` (`1.27×` vs v0.4.0)
  - `1280×720 @ 2 spp`: **`446.2 ms/f` (`2.24 FPS`)**, MP4 `338 ms`
  - `1280×720 @ 4 spp`: **`782.1 ms/f` (`1.28 FPS`)**, MP4 `223 ms`
  - `1920×1080 @ 2 spp`: **`1669.8 ms/f` (`0.60 FPS`)**, MP4 `627 ms` *(throttled tail)*
  - `1920×1080 @ 4 spp`: **`2751.2 ms/f` (`0.36 FPS`)**, MP4 `512 ms` *(throttled tail; cool A/B median `1772.9 ms/f`)*
- **Kernel improvements**: `Bvh::occluded` early-out shadow rays, low-throughput (`< 0.04`) diffuse early exit, multi-core 512-entry `exp()` LUT A-Trous denoiser, `Ray::new_unit`, 1025-entry sRGB LUT, multi-core `apply_bloom`, early-out `hit_aabb` preserved (verified faster than branchless), dead-code warning removed.
- **Razor-sharp vector charts**: Added pure-SVG `docs/summary.svg` & `docs/benchmarks.svg` plus 3× Retina PNGs (`3360×3030`, `3600×2448`) rendered via headless Chromium. Raw data in `docs/v041_720p_1080p_bench.json`.

## [0.4.0] - 2026-12-19

Animation & Video release — verified with **interleaved 5-run back-to-back benchmark vs v0.3.0** (zero regressions; 6/7 kernels faster, 1 tied, **`615 KB`** binary, `8/8` tests, `0` warnings):

- **Declarative DSL Keyframes & Easings**: `key(t0, v0, t1, v1, ...)`, `ease_in`, `ease_out`, `ease_in_out`, `bounce` (`examples/bounce.pipe`).
- **Animated `.glb` Export**: Real glTF 2.0 `animations[]` (`translation` samplers) — plays natively in Blender, Three.js, Unity & Godot (`5.96 ms` for 24 keyframes).
- **Temporal Motion Blur**: `--motion-blur N` sub-frame shutter averaging.
- **Direct `--audio` MP4 Muxing**: `--out clip.mp4 --audio track.mp3` muxes H.264 + AAC in one `ffmpeg` pass (`24f`, `184 KB` in `6.93 s`).
- **Video Render Benchmark (`pocket3d video-bench`)**: `320×180 @ 4 spp` = **`12.36 FPS`**, `320×180 @ 8 spp` = **`7.90 FPS`**, `480×270 @ 4 spp` = **`6.14 FPS`**, `640×360 @ 4 spp` = **`3.60 FPS`** on Snapdragon 8 Gen 3 (`SM8650`, ARM NEON).
- **CPU vs GPU Check**: CPU `libx264` verified (`323 ms` for 24f `640×360`); GPU `h264_mediacodec` / `h264_vulkan` unavailable inside CLI sandbox (`gralloc-mapper missing`). Raw data saved in `docs/v040_back_to_back.json`.
- Fixed `pocket3d bench` header label (`v0.4.0`).

## [0.3.0] - 2026-12-19

CSG vertex welding, crease normals, 4-wide ARM NEON AABB packet, A-Trous denoiser + bloom, ISO 10303-21 `.step` AP214 CAD export, direct `ffmpeg` MP4 pipe, FABRIK IK, 5-tool MCP server (`docs/MCP_SETUP.md`), and `bench/compare.py`.

## [0.2.0] - 2026-12-19

Phase 2 release — BSP CSG booleans, smooth shading, procedural shaders, denoising, ARM NEON SIMD, and white-theme benchmarks.

## [0.1.0] - 2026-12-19

Initial zero-dependency pure-Rust monorepo launch (`515 KB` Android ARM64 binary).
