---
name: pocket3d
description: Build watertight 3D models, PBR GLB/STL/OBJ exports, multi-core path-traced PNG renders, and Y4M animations on Android ARM64, Linux, macOS, or Windows using pocket3d-rs (zero-dependency pure-Rust MIT engine + MCP server).
---

# `pocket3d-rs` Agent Skill

Use `pocket3d` (CLI or `pocket3d mcp` stdio server) to construct 3D props, product shots, CAD parts, and orbit animations in milliseconds.

## Workflow
1. Call `pocket3d spec` (or MCP `pocket3d_spec`) once to read the compact Pipe DSL reference.
2. Write a `.pipe` scene script with primitives (`box`, `sphere`, `cyl`, `cone`, `hollow_cyl`, `torus`, `plane`), pipe ops (`| move`, `| rot`, `| scale`, `| mirror`, `| array`, `| radial`, `| on`, `| join`, `| mat`), camera, lights, and sky.
3. Run `pocket3d eval scene.pipe --out scene.glb --json` and inspect `WT`, `NM`, `B`, `g`, `vol`, `bbox`, and `warnings` (near-miss gaps).
4. Fix any open edges or near-miss gaps, then render a preview with `pocket3d render scene.pipe --out preview.png --width 480 --height 270 --samples 16`.
5. For MP4 video animations, render `.y4m` with `--frames` / `--fps` and convert via `ffmpeg -y -i clip.y4m -pix_fmt yuv420p clip.mp4`.
