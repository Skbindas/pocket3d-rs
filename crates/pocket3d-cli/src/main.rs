//! `pocket3d` CLI v0.4.1 — pure-Rust 3D modeling, CSG, path-tracing & MCP engine.

use std::env;
use std::fs;
use std::path::Path;
use std::process;
use std::time::Instant;

use pocket3d_core::{
    aabb_hit4_simd, check_near_misses, csg_subtract, export_animated_glb, export_glb, export_obj,
    export_step, export_stl, export_three_manifest, inspect_part, simd_backend, Mesh, Vec3,
};
use pocket3d_lang::{eval_script, eval_script_at, EvalContext, SPEC_TEXT};
use pocket3d_mcp::run_stdio_server;
use pocket3d_render::{blend_frames, render_scene, write_mp4_ffmpeg_audio, write_png, write_y4m};

fn print_help() {
    println!(
        "\
pocket3d 0.4.1 — Pure-Rust 3D modeling, CSG, animation, path-tracing & MCP engine (MIT)
SIMD backend: {}

Usage:
  pocket3d spec
  pocket3d eval <scene.pipe> [--out model.glb|stl|obj|step|json] [--frames N --fps R] [--json]
  pocket3d inspect <scene.pipe> [--json]
  pocket3d render <scene.pipe> --out out.png|out.y4m|out.mp4 [--width W] [--height H] [--samples N] [--frames F] [--fps R] [--motion-blur M] [--audio track.mp3]
  pocket3d bench
  pocket3d video-bench
  pocket3d mcp
",
        simd_backend()
    );
}

fn read_flag<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].as_str())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_help();
        return;
    }

    let cmd = args[1].as_str();
    match cmd {
        "spec" => print!("{}", SPEC_TEXT),
        "--help" | "-h" | "help" => print_help(),
        "--version" | "-V" => println!("pocket3d 0.4.1 ({})", simd_backend()),
        "mcp" => {
            if let Err(e) = run_stdio_server() {
                eprintln!("mcp error: {}", e);
                process::exit(1);
            }
        }
        "eval" | "inspect" => {
            let Some(file) = args.get(2) else {
                eprintln!("usage: pocket3d {} <scene.pipe> [--out file.glb|stl|obj|step|json] [--json]", cmd);
                process::exit(2);
            };
            let src = fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("failed to read {}: {}", file, e);
                process::exit(1);
            });
            let t0 = Instant::now();
            let scene = eval_script(&src, &EvalContext::default()).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let as_json = args.iter().any(|a| a == "--json");
            let warnings = check_near_misses(&scene.parts, 0.05);

            if let Some(out) = read_flag(&args, "--out") {
                let p = Path::new(out);
                let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
                let res = match ext.as_str() {
                    "stl" => export_stl(&scene.parts, p),
                    "obj" => export_obj(&scene.parts, p),
                    "step" | "stp" => export_step(&scene.parts, p),
                    "json" => {
                        let glb_name = format!(
                            "{}.glb",
                            p.file_stem().and_then(|s| s.to_str()).unwrap_or("scene")
                        );
                        export_three_manifest(&scene.parts, &scene.camera, &scene.lights, &glb_name, p)
                    }
                    _ => {
                        let anim_frames: u32 = read_flag(&args, "--frames").and_then(|v| v.parse().ok()).unwrap_or(scene.render.frames);
                        let anim_fps: u32 = read_flag(&args, "--fps").and_then(|v| v.parse().ok()).unwrap_or(scene.render.fps);
                        if anim_frames > 1 {
                            let mut times = Vec::with_capacity(anim_frames as usize);
                            let mut tracks: Vec<Vec<[f32; 3]>> = vec![Vec::with_capacity(anim_frames as usize); scene.parts.len()];
                            for fi in 0..anim_frames {
                                times.push(fi as f32 / anim_fps.max(1) as f32);
                                let fs_scene = eval_script(&src, &EvalContext { frame: fi, frames: anim_frames, fps: anim_fps }).unwrap();
                                for (pi, part) in fs_scene.parts.iter().enumerate() {
                                    if pi < tracks.len() {
                                        tracks[pi].push(part.mesh.bbox().center().to_gltf_yup());
                                    }
                                }
                            }
                            export_animated_glb(&scene.parts, &times, &tracks, p)
                        } else {
                            export_glb(&scene.parts, p)
                        }
                    }
                };
                if let Err(e) = res {
                    eprintln!("export error: {}", e);
                    process::exit(1);
                }
            }
            let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;

            if as_json {
                let parts_j: Vec<String> = scene.parts.iter().map(|p| inspect_part(p).to_json()).collect();
                let warns_j: Vec<String> = warnings
                    .iter()
                    .map(|w| format!("\"{}\"", w.warning_line().replace('"', "\\\"")))
                    .collect();
                println!(
                    "{{\"ok\":true,\"ms\":{:.3},\"parts\":[{}],\"warnings\":[{}]}}",
                    elapsed_ms,
                    parts_j.join(","),
                    warns_j.join(",")
                );
            } else {
                for w in &warnings {
                    println!("{}", w.warning_line());
                }
                for p in &scene.parts {
                    println!("{}", inspect_part(p).summary_line());
                }
                println!("done in {:.2} ms", elapsed_ms);
            }
        }
        "render" => {
            let Some(file) = args.get(2) else {
                eprintln!("usage: pocket3d render <scene.pipe> --out out.png|out.y4m|out.mp4");
                process::exit(2);
            };
            let out_str = read_flag(&args, "--out").unwrap_or("render.png");
            let src = fs::read_to_string(file).unwrap_or_else(|e| {
                eprintln!("failed to read {}: {}", file, e);
                process::exit(1);
            });
            let probe = eval_script(&src, &EvalContext::default()).unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                process::exit(1);
            });
            let width = read_flag(&args, "--width").and_then(|v| v.parse().ok()).unwrap_or(probe.render.width);
            let height = read_flag(&args, "--height").and_then(|v| v.parse().ok()).unwrap_or(probe.render.height);
            let samples = read_flag(&args, "--samples").and_then(|v| v.parse().ok()).unwrap_or(probe.render.samples);
            let frames = read_flag(&args, "--frames").and_then(|v| v.parse().ok()).unwrap_or(probe.render.frames);
            let fps = read_flag(&args, "--fps").and_then(|v| v.parse().ok()).unwrap_or(probe.render.fps);
            let motion_blur = read_flag(&args, "--motion-blur").and_then(|v| v.parse().ok()).unwrap_or(probe.render.motion_blur).max(1);
            let audio_opt = read_flag(&args, "--audio").map(Path::new);

            let t0 = Instant::now();
            let out_path = Path::new(out_str);
            let ext = out_path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();

            if ext == "y4m" || ext == "mp4" || frames > 1 {
                let mut bufs = Vec::with_capacity(frames as usize);
                for f_idx in 0..frames {
                    if motion_blur > 1 {
                        let mut subs = Vec::with_capacity(motion_blur as usize);
                        let spp_sub = (samples / motion_blur).max(1);
                        for sb in 0..motion_blur {
                            let frac = (sb as f64 / motion_blur as f64) - 0.5;
                            let ff = (f_idx as f64 + frac * 0.5).max(0.0);
                            let s = eval_script_at(&src, ff, frames, fps).unwrap_or_else(|e| {
                                eprintln!("frame {} error: {}", f_idx, e);
                                process::exit(1);
                            });
                            subs.push(render_scene(&s, width, height, spp_sub));
                        }
                        bufs.push(blend_frames(&subs));
                    } else {
                        let s = eval_script(&src, &EvalContext { frame: f_idx, frames, fps }).unwrap_or_else(|e| {
                            eprintln!("frame {} error: {}", f_idx, e);
                            process::exit(1);
                        });
                        bufs.push(render_scene(&s, width, height, samples));
                    }
                }
                if ext == "mp4" {
                    write_mp4_ffmpeg_audio(&bufs, fps, out_path, audio_opt).unwrap_or_else(|e| {
                        eprintln!("mp4 ffmpeg error: {}", e);
                        process::exit(1);
                    });
                } else if ext == "y4m" {
                    write_y4m(&bufs, fps, out_path).unwrap_or_else(|e| {
                        eprintln!("write y4m error: {}", e);
                        process::exit(1);
                    });
                } else {
                    let stem = out_path.file_stem().and_then(|s| s.to_str()).unwrap_or("frame");
                    let parent = out_path.parent().unwrap_or_else(|| Path::new("."));
                    for (i, fb) in bufs.iter().enumerate() {
                        let fp = parent.join(format!("{}_{:04}.png", stem, i));
                        write_png(fb, &fp).unwrap();
                    }
                }
                println!(
                    "rendered {} frames ({}x{}, {} spp, {} fps) in {:.2} ms -> {}",
                    frames, width, height, samples, fps, t0.elapsed().as_secs_f64() * 1000.0, out_str
                );
            } else {
                let fb = render_scene(&probe, width, height, samples);
                write_png(&fb, out_path).unwrap_or_else(|e| {
                    eprintln!("write png error: {}", e);
                    process::exit(1);
                });
                println!(
                    "rendered {}x{} ({} spp) in {:.2} ms -> {}",
                    width, height, samples, t0.elapsed().as_secs_f64() * 1000.0, out_str
                );
            }
        }
        "bench" => {
            let sample = r#"
floor = plane(16) | mat("walnut")
mug = hollow_cyl(0.42, 0.06, 0.95, segs=36) | on(floor) | smooth(45) | mat("ceramic")
handle = torus(0.24, 0.055, segs=24, minor_segs=12) | rot(90, 0, 0) | move(0.40, 0, 0.48) | smooth() | mat("ceramic")
sphere_obj = sphere(0.32, segs=28) | on(floor) | move(-1.1, 0.4, 0) | smooth() | mat("brass")
glass_obj = sphere(0.28, segs=28) | on(floor) | move(0.95, 0.65, 0) | smooth() | mat("glass")
camera((2.6, -3.1, 1.9), (0.0, 0.2, 0.42), fov=40)
light((3.2, -2.5, 4.5), color=(1.0, 0.95, 0.86), intensity=26, radius=0.6)
render(width=320, height=180, samples=8, denoise=1, bloom=0.12)
"#;
            let t0 = Instant::now();
            let scene = eval_script(sample, &EvalContext::default()).unwrap();
            let eval_ms = t0.elapsed().as_secs_f64() * 1000.0;

            let tc = Instant::now();
            let a = Mesh::cuboid(2.0, 2.0, 2.0);
            let mut b = Mesh::cuboid(1.0, 1.0, 3.0);
            b.translate(Vec3::new(0.0, 0.0, -0.5));
            let csg_out = csg_subtract(&a, &b);
            let csg_ms = tc.elapsed().as_secs_f64() * 1000.0;

            let tb = Instant::now();
            let _bv = Mesh::bevel_box(1.5, 1.2, 0.8, 0.12);
            let bevel_ms = tb.elapsed().as_secs_f64() * 1000.0;

            // Measure 10,000 4-wide AABB packet intersection tests (40,000 ray-box checks)
            let ts = Instant::now();
            let mut hits = 0u32;
            for i in 0..10_000u32 {
                let ox = std::hint::black_box((i & 7) as f32 * 0.001);
                let m = aabb_hit4_simd(
                    [ox, -3.0, 0.5],
                    [1000.0, 1.0, 1000.0],
                    [-1.0, 2.0, -0.5, 5.0],
                    [-1.0, -1.0, -1.0, -1.0],
                    [0.0, 0.0, 0.0, 0.0],
                    [1.0, 4.0, 0.5, 6.0],
                    [1.0, 1.0, 1.0, 1.0],
                    [2.0, 2.0, 2.0, 2.0],
                    [10.0, 10.0, 10.0, 10.0],
                );
                hits += m.count_ones();
            }
            let simd_ms = ts.elapsed().as_secs_f64() * 1000.0;

            let tmp_glb = env::temp_dir().join("pocket3d_bench.glb");
            let t1 = Instant::now();
            export_glb(&scene.parts, &tmp_glb).unwrap();
            let glb_ms = t1.elapsed().as_secs_f64() * 1000.0;
            let glb_bytes = fs::metadata(&tmp_glb).map(|m| m.len()).unwrap_or(0);
            let _ = fs::remove_file(&tmp_glb);

            let tmp_step = env::temp_dir().join("pocket3d_bench.step");
            let tst = Instant::now();
            export_step(&scene.parts[1..2], &tmp_step).unwrap();
            let step_ms = tst.elapsed().as_secs_f64() * 1000.0;
            let step_bytes = fs::metadata(&tmp_step).map(|m| m.len()).unwrap_or(0);
            let _ = fs::remove_file(&tmp_step);

            let t2 = Instant::now();
            let _fb = render_scene(&scene, 320, 180, 8);
            let render_ms = t2.elapsed().as_secs_f64() * 1000.0;

            let tris: usize = scene.parts.iter().map(|p| p.mesh.faces.len()).sum();
            println!(
                "pocket3d v0.4.1 bench [{}] ({} parts, {} tris):\n  eval:       {:.3} ms\n  csg_cut:    {:.3} ms ({} verts, {} tris welded)\n  bevel_box:  {:.3} ms\n  neon_40k:   {:.3} ms (hits={})\n  glb:        {:.3} ms ({} bytes)\n  step:       {:.3} ms ({} bytes)\n  render+at:  {:.2} ms (320x180, 8 spp, A-Trous + bloom)",
                simd_backend(),
                scene.parts.len(),
                tris,
                eval_ms,
                csg_ms,
                csg_out.vertices.len(),
                csg_out.faces.len(),
                bevel_ms,
                simd_ms,
                hits,
                glb_ms,
                glb_bytes,
                step_ms,
                step_bytes,
                render_ms
            );
        }
        "video-bench" => {
            let src = r#"
floor = plane(14) | mat("checker", shader="checker")
ball = sphere(0.42, segs=24) | on(floor) | move(0, 0, bounce(abs(sin(radians(180 * t))))) | smooth() | mat("brass")
angle = radians(360 * frame / frames)
camera((3.2 * sin(angle), -3.2 * cos(angle), 1.65), (0, 0, 0.55), fov=42)
light((3.0, -2.5, 4.5), color=(1.0, 0.95, 0.86), intensity=26, radius=0.6)
render(denoise=1)
"#;
            println!("pocket3d v0.4.1 video-bench [{}] (orbit + bounce, multi-core A-Trous LUT):", simd_backend());
            for &(w, h, spp, nframes) in &[
                (320u32, 180u32, 4u32, 12u32),
                (640, 360, 4, 8),
                (1280, 720, 2, 4),
                (1280, 720, 4, 4),
                (1920, 1080, 2, 3),
                (1920, 1080, 4, 3),
            ] {
                let t0 = Instant::now();
                let mut frames = Vec::with_capacity(nframes as usize);
                for fi in 0..nframes {
                    let s = eval_script(src, &EvalContext { frame: fi, frames: nframes, fps: 24 }).unwrap();
                    frames.push(render_scene(&s, w, h, spp));
                }
                let render_ms = t0.elapsed().as_secs_f64() * 1000.0;
                let mp4 = env::temp_dir().join(format!("p3d_vb_{}x{}_{}.mp4", w, h, spp));
                let te = Instant::now();
                let enc_ok = write_mp4_ffmpeg_audio(&frames, 24, &mp4, None).is_ok();
                let enc_ms = te.elapsed().as_secs_f64() * 1000.0;
                let sz = fs::metadata(&mp4).map(|m| m.len()).unwrap_or(0);
                let _ = fs::remove_file(&mp4);
                let ms_per_frame = render_ms / nframes as f64;
                let eff_fps = 1000.0 / ms_per_frame.max(1e-6);
                println!(
                    "  {}x{} @ {} spp ({}f): {:6.1} ms/frame ({:5.2} FPS) | mp4_enc={:5.0} ms | size={} KB | ok={}",
                    w, h, spp, nframes, ms_per_frame, eff_fps, enc_ms, sz / 1024, enc_ok
                );
            }
        }
        _ => {
            eprintln!("unknown command: {}", cmd);
            print_help();
            process::exit(2);
        }
    }
}
