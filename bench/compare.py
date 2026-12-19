#!/usr/bin/env python3
"""Same-harness cross-engine benchmark runner for pocket3d-rs (and optional Bob/Sculta/Blender).

Usage:
  python3 bench/compare.py
"""

from __future__ import annotations

import json
import shutil
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
POCKET3D = ROOT / "target" / "release" / "pocket3d"
SCENES = [ROOT / "examples" / "mug.pipe", ROOT / "examples" / "lamp.pipe", ROOT / "examples" / "csg_showcase.pipe"]


def bench_cmd(cmd: list[str], runs: int = 5) -> dict[str, float]:
    times: list[float] = []
    for _ in range(runs):
        t0 = time.perf_counter()
        subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        times.append((time.perf_counter() - t0) * 1000.0)
    return {
        "median_ms": round(statistics.median(times), 2),
        "min_ms": round(min(times), 2),
        "max_ms": round(max(times), 2),
    }


def main() -> None:
    report: dict[str, object] = {"pocket3d": {}}
    with tempfile.TemporaryDirectory() as td:
        out_glb = str(Path(td) / "out.glb")
        for sc in SCENES:
            report["pocket3d"][sc.name] = bench_cmd([str(POCKET3D), "eval", str(sc), "--out", out_glb])
        for opt_bin in ("bob", "sculta", "blender"):
            found = shutil.which(opt_bin)
            report[f"{opt_bin}_installed"] = bool(found)
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
