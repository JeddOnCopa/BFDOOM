"""Run a deterministic contact, guard, jump and crouch workload in Brainfuck."""

import argparse
import hashlib
import json
from pathlib import Path
import sys
from time import perf_counter_ns

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.build import generate
from bfdoom.combat_routes import CROUCH, GUARD, JUMP, MELEE, RELEASE
from bfdoom.realtime_routes import action, held, ticks, walk
from bfdoom.vm import compile_source
from tools.benchmark_immersion_replays import measure

ROOM = (("################", "#X.............#") + ("#..............#",) * 13
        + ("################",), (3, 7), (("T", 5, 7), ("E", 9, 6)))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--report", required=True, type=Path)
    parser.add_argument("--sustained", action="store_true")
    args = parser.parse_args()
    start = perf_counter_ns()
    room = (*ROOM[:2], ()) if args.sustained else ROOM
    source = generate("combat-momentum", levels=(room,), profile="medium")
    generation_ms = (perf_counter_ns() - start) / 1e6
    sequence = (
        bytes([135, 1]) + MELEE + action(1) + ticks(1),
        GUARD + held(1) + ticks(12), held(0) + ticks(5),
        RELEASE + action(1) + JUMP + ticks(3), ticks(5),
        CROUCH + GUARD + ticks(12), RELEASE + ticks(7),
        bytes([130, 12, 0]) + held(2) + ticks(12),
    )
    if args.sustained:
        circuit = (
            held(1) + JUMP + action(1) + ticks(32) + held(0)
            + CROUCH + walk(8, 32) + GUARD + walk(2, 32) + RELEASE + walk(4, 32)
        )
        sequence = (bytes([135, 1]) + circuit * 5,) + (circuit * 5,) * 5
    result = {"vm": "optimized Python", "presentation": "none",
              "generation_ms": generation_ms, "source_bytes": len(source),
              "source_sha256": hashlib.sha256(source).hexdigest(),
              **measure(compile_source(source), sequence)}
    if args.sustained:
        result["simulated_ticks"] = 3840
    args.report.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
