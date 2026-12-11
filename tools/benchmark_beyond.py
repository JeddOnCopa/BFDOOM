"""Compare the same SDL executable and idle workload across world sizes."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import subprocess
from time import perf_counter

from benchmark_glyph import ROOT, measurements
from bfdoom.beyond import WORLDS, generate_beyond
from bfdoom.build import generate


def run(executable, artifact, seconds):
    env = dict(os.environ, SDL_VIDEODRIVER="dummy", SDL_RENDER_DRIVER="software")
    start = perf_counter()
    completed = subprocess.run(
        [str(executable), "--combat-input", "--no-mouse", "--seconds", str(seconds), str(artifact)],
        env=env, capture_output=True, text=True, check=True, timeout=seconds + 90,
    )
    elapsed = perf_counter() - start
    results = measurements(completed.stderr)
    return {**results, "process_seconds": elapsed,
            "startup_and_teardown_ms": 1000 * (elapsed - results["seconds"])}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--report", type=Path, required=True)
    parser.add_argument("--sustained", action="store_true")
    args = parser.parse_args()
    exe = args.executable.resolve(strict=True)
    output = ROOT / "build"
    output.mkdir(exist_ok=True)
    report = {"platform": platform.platform(), "driver": "SDL dummy/software",
              "executable_sha256": sha256(exe.read_bytes()).hexdigest(), "profiles": {}}
    for name in ("baseline", *WORLDS):
        start = perf_counter()
        if name == "baseline":
            source = generate("combat-momentum", profile="medium")
            width = height = 16
            path = output / "combat-momentum-medium.bf"
        else:
            source = generate_beyond(name)
            rows = WORLDS[name][0]
            width, height = len(rows[0]), len(rows)
            path = output / f"beyond-256-{name}.bf"
        generation = 1000 * (perf_counter() - start)
        if name == "baseline":
            if path.read_bytes() != source:
                raise ValueError("baseline artifact differs from regenerated source")
        else:
            if path.exists() and path.read_bytes() != source:
                raise ValueError(f"{path.name} differs from regenerated source")
            if not path.exists():
                path.write_bytes(source)
        if source.translate(None, b"><+-.,[]"):
            raise ValueError(f"{path.name} includes characters outside Brainfuck")
        report["profiles"][name] = {
            "world": [width, height], "viewport": [33, 21], "bytes": len(source),
            "sha256": sha256(source).hexdigest(), "generation_ms": generation,
            **run(exe, path, 5),
        }
    if args.sustained:
        # Boundary Lab keeps its sentry separated from the idle start by a door.
        report["small_60s"] = run(exe, output / "beyond-256-small.bf", 60)
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
