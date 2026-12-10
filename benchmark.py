"""Benchmark fixed BFDOOM workloads with in-memory I/O and output validation."""

import argparse
from hashlib import sha256
import json
from math import ceil
from pathlib import Path
import platform
import tracemalloc
from statistics import median
from time import perf_counter

from bfdoom.build import generate
from bfdoom.routes import VICTORY, DEFEAT
from bfdoom.source_trace import trace_source
from bfdoom.vm import compile_source, run

CLASSIC = {
    "first": (b"x", 1, b"X quit\n"),
    "victory": (b"ffddffrwwwww", 13, b"VICTORY\n"),
    "defeat": (b"fddwwwwr............", 11, b"DEFEAT\n"),
}


INTRO = b"ffddffrwwwww"
MIDDLE = b"awdo2ff1wwaffwaw"
CARDINAL = {
    "first": (b"x", 1, b"X quit\n"),
    "victory": (INTRO + MIDDLE + b"aadd2rffrffwwwwaaw", 49, b"VICTORY\n"),
    "defeat": (INTRO + MIDDLE + b"wwww.............", 40, b"DEFEAT\n"),
}


CAMPAIGN = {
    "first": (b"x", 1, b"X quit\n"),
    "victory": (VICTORY, 75, b"VICTORY\n"),
    "defeat": (DEFEAT, 60, b"DEFEAT\n"),
    "oblique": (b"eee....x", 8, b"X quit\n"),
}


def trial(source, optimize, workload, scenarios):
    commands, expected_frames, ending = scenarios[workload]
    inputs = iter(commands)
    started = perf_counter()
    program = compile_source(source, optimize=optimize)
    compiled = perf_counter()
    output = bytearray()
    frames = []
    previous = compiled

    def write(byte):
        nonlocal previous
        output.append(byte)
        if byte == 10 and output.endswith(b"X quit\n"):
            now = perf_counter()
            frames.append(now - previous)
            previous = now

    run(program, lambda: next(inputs, None), write)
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


def measure(source, *, optimize, workload, rounds, warmup, scenarios=CAMPAIGN):
    for _ in range(warmup):
        trial(source, optimize, workload, scenarios)
    compilation = []
    frames = []
    fingerprints = set()
    for _ in range(rounds):
        elapsed, samples, count, digest = trial(source, optimize, workload, scenarios)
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
    parser.add_argument("--workload", choices=CAMPAIGN,
                        help="defaults to victory, or first with --plain")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--classic", action="store_true", help="benchmark the v0.2.0 base map")
    mode.add_argument("--cardinal", action="store_true", help="benchmark the v0.3.0 campaign")
    parser.add_argument("--profile", action="store_true",
                        help="also count source operations and measure Python allocation peaks")
    args = parser.parse_args()
    if args.rounds < 1 or args.warmup < 0:
        parser.error("--rounds must be positive and --warmup must be nonnegative")
    map_name = "base" if args.classic else "cardinal" if args.cardinal else "campaign"
    started = perf_counter()
    generated = generate(map_name)
    generation_ms = (perf_counter() - started) * 1000
    source = generated if map_name != "campaign" else (Path(__file__).resolve().parent / "doom.bf").read_bytes()
    if source != generated:
        raise RuntimeError("checked-in source differs from regenerated source")
    scenarios = CLASSIC if args.classic else CARDINAL if args.cardinal else CAMPAIGN
    workload = args.workload or ("first" if args.plain else "victory")
    if workload not in scenarios:
        parser.error(f"{workload} is unavailable in {map_name} mode")
    report = measure(source, optimize=not args.plain, workload=workload,
                     rounds=args.rounds, warmup=args.warmup, scenarios=scenarios)
    report["generation_ms"] = round(generation_ms, 3)
    if args.profile:
        commands = scenarios[workload][0]
        executed, cells, intervals, output = trace_source(source, commands)
        if sha256(output).hexdigest() != report["output_sha256"]:
            raise RuntimeError("source trace output differs from VM output")
        tracemalloc.start()
        try:
            program = compile_source(source, optimize=not args.plain)
            inputs = iter(commands)
            sink = bytearray()
            run(program, lambda: next(inputs, None), sink.append)
            _, peak = tracemalloc.get_traced_memory()
        finally:
            tracemalloc.stop()
        report.update(source_steps_total=executed, cells_touched=cells,
                      source_steps_per_frame=intervals, python_peak_bytes=peak)
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
