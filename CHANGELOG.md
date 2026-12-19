# Changelog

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
