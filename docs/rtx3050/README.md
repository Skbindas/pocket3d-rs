# pocket3d-rs · GeForce RTX 3050 Laptop GPU

Measured on Windows x86-64, 21 December 2026. NVIDIA driver 617.42, 4 GB dedicated memory, release build at [the tested revision](https://github.com/Skbindas/pocket3d-rs/tree/7a5c353381d6a17811033482622429486b4c3aac). This is a single laptop under normal desktop load. Power settings, thermal conditions and other applications can change the timings.

The 12-frame orbit took 15.13 s to render on the CPU at 1280 × 720. Encoding that sequence with FFmpeg and NVIDIA NVENC took a median 1.242 s across five runs. All five files decoded to 12 H.264 frames.

## Reproduce

Run from the project root after a release build with the binary on PATH. Use a fresh output directory. We used FFmpeg 9.0.2, GPU index 0.

```sh
pocket3d render examples/orbit.pipe --out orbit.y4m --width 1280 --height 720 --samples 2 --frames 12 --fps 24
ffmpeg -nostdin -loglevel error -y -i orbit.y4m -an -c:v h264_nvenc -gpu 0 -preset p4 -cq 20 -pix_fmt yuv420p orbit.mp4
ffprobe -v error -select_streams v:0 -show_entries stream=width,height,nb_read_frames,codec_name -count_frames -of json orbit.mp4
```

The render was timed once. Discard one encoder warm-up, then time the complete FFmpeg process for each repetition. This includes startup and disk I/O. The encoder was explicitly selected. The Rust path tracer ran on CPU. The short clip is sensitive to startup time and is unsuitable for extrapolating sustained FPS.

[Recorded measurements](results.json) · [Earlier documentation](https://github.com/Skbindas/pocket3d-rs/blob/7a5c353381d6a17811033482622429486b4c3aac/README.md)
