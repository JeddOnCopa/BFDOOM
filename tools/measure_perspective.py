"""Compare Perspective FOVs using the existing MSVC SDL3 frontend."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import subprocess
import sys
from time import perf_counter

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.perspective import DEFAULT_FOV, FOVS, LAB, generate_perspective
from bfdoom.visual import VisualCampaign


def build(path, generate):
    start = perf_counter()
    data = generate()
    elapsed = perf_counter() - start
    if data.translate(None, b"><+-.,[]"):
        raise ValueError(f"non-Brainfuck data in {path.name}")
    if path.exists() and path.read_bytes() != data:
        raise ValueError(f"{path.name} does not match the current generator")
    path.write_bytes(data)
    return {"bytes": len(data), "sha256": sha256(data).hexdigest(), "build_ms": elapsed * 1000}


def run(exe, path, seconds, capture=None, resolution="320x200"):
    env = dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_RENDER_DRIVER="software")
    command = [str(exe), "--hybrid", "--no-mouse", "--resolution", resolution, "--seconds", str(seconds)]
    if capture:
        command.extend(["--capture-frame", str(capture)])
    result = subprocess.run(command + [str(path)], env=env, capture_output=True, text=True,
                            timeout=seconds + 120, check=True)
    metrics = {}
    for line in result.stderr.splitlines():
        if not line.startswith(("seconds=", "hybrid_payload_bytes=")) and "_samples=" not in line:
            continue
        for item in line.split():
            key, value = item.split("=", 1)
            metrics[key] = (value == "true" if value in ("true", "false")
                            else float(value) if "." in value else int(value))
    if not metrics.get("frames"):
        raise RuntimeError(f"BFSDL produced no frames:\n{result.stderr}")
    return metrics


def legacy():
    game = VisualCampaign((LAB,))
    game.packet_loop()
    return game.bf.source()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--sustained", action="store_true")
    parser.add_argument("--repeats", type=int, default=5)
    args = parser.parse_args()
    if args.repeats < 1:
        parser.error("repeats must be positive")
    exe = args.executable.resolve(strict=True)
    output = args.output.resolve()
    captures = output / "perspective-scale-captures"
    captures.mkdir(parents=True, exist_ok=True)
    result = {"driver": "SDL dummy/software", "platform": platform.platform(),
              "exe_sha256": sha256(exe.read_bytes()).hexdigest(), "rays": 33, "profiles": {}}
    old = output / "perspective-scale-lab-visual-evolution.bf"
    result["legacy"] = build(old, legacy)
    run(exe, old, 1, captures / "visual-evolution-60.bmp")
    for fov in FOVS:
        suffix = "" if fov == DEFAULT_FOV else f"-fov{fov}"
        path = output / f"perspective-scale-lab{suffix}.bf"
        metadata = build(path, lambda: generate_perspective(scenario="lab", fov=fov))
        run(exe, path, 1, captures / f"perspective-{fov}.bmp")
        result["profiles"][str(fov)] = {**metadata, "runs": []}
        if fov in (75, 90, 100):
            repeats = args.repeats if fov == DEFAULT_FOV else 1
            for _ in range(repeats):
                result["profiles"][str(fov)]["runs"].append(run(exe, path, 5))
        print(f"FOV {fov}: capture and requested samples complete", flush=True)
    if args.sustained:
        # The Lab's active enemies can end an unattended run early.
        sandbox = output / "perspective-scale-hybrid.bf"
        result["sustained_artifact"] = build(sandbox, generate_perspective)
        result["sustained_90_sandbox"] = run(exe, sandbox, 60)
    (output / "perspective-scale-sdl.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
