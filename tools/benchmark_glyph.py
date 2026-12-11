"""Compare the shipped scene and generated glyph profiles on one BFSDL."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import subprocess
import sys


ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.build import generate
from bfdoom.glyph import PROFILES


def measurements(log):
    result = {}
    for line in log.splitlines():
        if line.startswith(("seconds=", "tick_batch_samples=", "brainfuck_render_samples=",
                            "sdl_present_samples=", "input_to_present_samples=")):
            for item in line.split():
                key, value = item.split("=", 1)
                result[key] = value == "true" if value in ("true", "false") else (
                    float(value) if "." in value else int(value)
                )
    if not result.get("frames"):
        raise RuntimeError(f"BFSDL did not produce a frame summary:\n{log}")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--seconds", type=int, default=5)
    suites = parser.add_mutually_exclusive_group()
    suites.add_argument("--immersion", action="store_true", help="compare Glyph medium and the Immersion profiles")
    suites.add_argument("--expansion", action="store_true", help="compare Immersion and Expansion at 33 × 21")
    suites.add_argument("--combat", action="store_true", help="compare Expansion and Combat & Momentum at 33 × 21")
    parser.add_argument("--report", type=Path)
    args = parser.parse_args()
    if args.seconds < 1:
        parser.error("--seconds must be positive")

    executable = args.executable.resolve()
    output = ROOT / "build" / "glyph-benchmark"
    output.mkdir(parents=True, exist_ok=True)
    report = {
        "platform": platform.platform(),
        "video_driver": "dummy/software",
        "workload": "idle startup scene, color enabled, no mouse",
        "seconds_requested": args.seconds,
        "executable_sha256": hashlib.sha256(executable.read_bytes()).hexdigest(),
        "profiles": {},
    }
    environment = dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_RENDER_DRIVER="software")
    workloads = [("baseline", "realtime", "legacy")]
    if args.immersion:
        workloads.append(("glyph-medium", "glyph", "medium"))
        workloads.extend((f"immersion-{profile}", "immersion", profile) for profile in PROFILES)
    elif args.expansion:
        workloads = [("immersion", "immersion", "medium"), ("expansion-A", "expansion", "medium")]
    elif args.combat:
        workloads = [("expansion", "expansion", "medium"),
                     ("combat-momentum", "combat-momentum", "medium")]
    else:
        workloads.extend((profile, "glyph", profile) for profile in PROFILES)
    for name, renderer, profile in workloads:
        if renderer == "realtime":
            source = ROOT / "realtime.bf"
        else:
            source = output / f"{renderer}-{profile}.bf"
            source.write_bytes(generate(renderer, profile=profile))
        completed = subprocess.run(
            [str(executable), "--no-mouse", "--seconds", str(args.seconds), str(source)],
            env=environment, capture_output=True, text=True, timeout=args.seconds + 90,
        )
        if completed.returncode:
            raise RuntimeError(f"BFSDL exited {completed.returncode}:\n{completed.stderr}")
        report["profiles"][name] = {
            "resolution": PROFILES[profile],
            "source_bytes": source.stat().st_size,
            "source_sha256": hashlib.sha256(source.read_bytes()).hexdigest(),
            **measurements(completed.stderr),
        }
        print(f"{name}: {report['profiles'][name]['fps']} FPS", flush=True)
    if args.report:
        args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
