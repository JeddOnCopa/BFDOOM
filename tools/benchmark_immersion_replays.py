"""Measure deterministic Brainfuck work separately from live presentation."""

import argparse
import json
from math import ceil
from pathlib import Path
import platform
from statistics import median
import sys
from time import perf_counter_ns

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.build import generate
from bfdoom.realtime_routes import BOSS_START, action, held, ticks
from bfdoom.vm import compile_source, run

ROOM = (("########", "#......#", "#......#", "#......#",
         "#......#", "#......#", "#.....X#", "########"), (1, 3),
        (("E", 4, 2), ("T", 4, 4)))

# Sequences represent the packets between requested frames.
CASES = {
    "static": (b"",) * 3,
    "movement": (held(1) + ticks(4), ticks(4), ticks(4)),
    "rotation": (held(32) + ticks(8), ticks(8), ticks(8)),
    "combat": (action(1) + ticks(1), ticks(12) + action(1) + ticks(1), ticks(8)),
    "fire_reload": (action(1) + ticks(1), action(2) + ticks(1), ticks(40)),
    "simultaneous": (held(1) + bytes([130, 5, 0]) + action(1) + ticks(4), ticks(3), ticks(3)),
    "multiple_enemies": (b"", ticks(30), ticks(60)),
    "compiler": (BOSS_START, action(1) + ticks(1), ticks(30) + action(1) + ticks(1)),
}


def summary(samples):
    ordered = sorted(samples)
    return {"samples": len(ordered), "median_ms": median(ordered) / 1e6,
            "p95_ms": ordered[ceil(len(ordered) * 0.95) - 1] / 1e6,
            "max_ms": ordered[-1] / 1e6}


def measure(program, sequence):
    payload = bytearray()
    labels = {}
    for events in sequence:
        labels[len(payload)] = "simulation"
        payload.extend(events)
        labels[len(payload)] = "render"
        payload.append(133)
    payload.append(0)
    index = 0
    started = 0
    samples = {"render": [], "simulation": []}
    sim_start = None

    def read():
        nonlocal index, started, sim_start
        event = labels.get(index)
        if event == "simulation":
            sim_start = perf_counter_ns()
        if event == "render":
            started = perf_counter_ns()
            if sim_start is not None:
                samples["simulation"].append(started - sim_start)
            sim_start = None
        if index == len(payload):
            return None
        value = payload[index]
        index += 1
        return value

    def write(byte):
        if byte == 30:
            samples["render"].append(perf_counter_ns() - started)

    run(program, read, write)
    if len(samples["render"]) != len(sequence):
        raise ValueError("replay ended before all measured frames")
    return {name: summary(values) for name, values in samples.items() if values}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    report = {"platform": platform.platform(), "vm": "optimized Python",
              "profile": "medium", "presentation": "none", "render_color": "enabled",
              "workloads": {}}
    for renderer in ("glyph", "immersion"):
        started = perf_counter_ns()
        program = compile_source(generate(renderer, profile="medium"))
        report[f"{renderer}_build_and_compile_ms"] = (perf_counter_ns() - started) / 1e6
        for scenario, sequence in CASES.items():
            active = program
            if scenario == "multiple_enemies":
                active = compile_source(generate(renderer, levels=(ROOM,), profile="medium"))
            enabled = (bytes([135, 1]) + sequence[0], *sequence[1:])
            report["workloads"].setdefault(scenario, {})[renderer] = measure(active, enabled)
            print(renderer, scenario, flush=True)
        del program, active
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
