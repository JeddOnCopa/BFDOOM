"""Benchmark fixed BFDOOM workloads with in-memory I/O and output validation."""

import argparse
from hashlib import sha256
import json
from math import ceil
from pathlib import Path
import platform
from statistics import median
from time import perf_counter

from bfdoom.vm import compile_source, run

WORKLOADS = {
    "first": (b"x", 1, b"X quit\n"),
    "victory": (b"ffddffwwwww", 12, b"VICTORY\n"),
    "defeat": (b"ddwwww" + b"." * 12, 10, b"DEFEAT\n"),
}


def trial(source, optimize, workload):
    commands, expected_frames, ending = WORKLOADS[workload]
    inputs = iter(commands)
    started = perf_counter()
    program = compile_source(source, optimize=optimize)
    compiled = perf_counter()
    output = bytearray()
    frames = []
    previous = compiled

    def read():
        nonlocal previous
        now = perf_counter()
        frames.append(now - previous)
        previous = now
        return next(inputs, None)

    run(program, read, output.append)
    finished = perf_counter()
    if workload != "first":
        frames.append(finished - previous)
    if (len(frames) != expected_frames or output.count(b"\x0c") != expected_frames
            or not output.endswith(ending)):
        raise RuntimeError(f"unexpected output for {workload}")
    return compiled - started, frames, len(program), sha256(output).hexdigest()


def milliseconds(samples):
    ordered = sorted(samples)
    return {
        "median": round(median(ordered) * 1000, 3),
        "p95": round(ordered[ceil(len(ordered) * .95) - 1] * 1000, 3),
        "max": round(ordered[-1] * 1000, 3),
    }


def measure(source, *, optimize, workload, rounds, warmup):
    for _ in range(warmup):
        trial(source, optimize, workload)
    compilation = []
    frames = []
    fingerprints = set()
    for _ in range(rounds):
        elapsed, samples, count, digest = trial(source, optimize, workload)
        compilation.append(elapsed)
        frames.extend(samples)
        fingerprints.add((count, digest))
    if len(fingerprints) != 1:
        raise RuntimeError("benchmark output is not deterministic")
    return {
        "mode": "optimized" if optimize else "plain",
        "workload": workload,
        "rounds": rounds,
        "warmup": warmup,
        "source_bytes": len(source),
        "source_sha256": sha256(source).hexdigest(),
        "operations": count,
        "output_sha256": digest,
        "frames": len(frames),
        "compile_ms": milliseconds(compilation),
        "frame_ms": milliseconds(frames),
        "python": platform.python_version(),
        "platform": platform.platform(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rounds", type=int, default=7)
    parser.add_argument("--warmup", type=int, default=1)
    parser.add_argument("--plain", action="store_true", help="disable VM optimization")
    parser.add_argument("--workload", choices=WORKLOADS,
                        help="defaults to victory, or first with --plain")
    args = parser.parse_args()
    if args.rounds < 1 or args.warmup < 0:
        parser.error("--rounds must be positive and --warmup must be nonnegative")
    source = (Path(__file__).resolve().parent / "doom.bf").read_bytes()
    workload = args.workload or ("first" if args.plain else "victory")
    report = measure(source, optimize=not args.plain, workload=workload,
                     rounds=args.rounds, warmup=args.warmup)
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
