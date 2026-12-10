"""Exercise a sustained, deterministic exploration and combat recording."""

import argparse
import hashlib
import json
from pathlib import Path
import sys
from time import perf_counter_ns

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.build import generate
from bfdoom.expansion_routes import FIRST_CLEAR, SECOND, reload_weapon
from bfdoom.realtime_routes import shots, walk
from bfdoom.vm import compile_source
from tools.benchmark_immersion_replays import measure


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", required=True, type=Path)
    args = parser.parse_args()
    started = perf_counter_ns()
    source = generate("expansion", profile="medium")
    generate_ms = (perf_counter_ns() - started) / 1e6
    started = perf_counter_ns()
    program = compile_source(source)
    compile_ms = (perf_counter_ns() - started) / 1e6
    circuit = walk(1, 32) + walk(8, 32) + walk(2, 32) + walk(4, 32)
    groups = {
        "first_encounter": (bytes([135, 1]) + shots(2, 12), reload_weapon(45),
                            shots(4, 12), reload_weapon(45) + shots(2, 12)),
        "exploration": (circuit * 6,) * 4,
        "arena_transition": (walk(1, 200), SECOND),
        "compiler": (walk(1, 16) + shots(1, 30),
                     reload_weapon(60) + shots(2, 30),
                     reload_weapon(60) + shots(2, 30)),
    }
    # One uninterrupted campaign. Measure renders at the end of each chunk.
    sequence = tuple(chunk for chunks in groups.values() for chunk in chunks)
    result = measure(program, sequence)
    data = {"vm": "optimized Python", "presentation": "none",
            "source_sha256": hashlib.sha256(source).hexdigest(),
            "source_bytes": len(source), "generation_ms": generate_ms,
            "compile_ms": compile_ms, "exploration_ticks": 3072,
            "scenes": {name: len(chunks) for name, chunks in groups.items()}, **result}
    args.report.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(data, indent=2))


if __name__ == "__main__":
    main()
