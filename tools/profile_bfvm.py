"""Attribute costs to traced emission regions without modifying the BF program."""

import argparse
import os
from contextlib import ExitStack
from hashlib import sha256
from itertools import accumulate, groupby
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.angular import AngularGrid
from bfdoom.angular_game import AngularCampaign
from bfdoom.campaign import Campaign
from bfdoom.emitter import IndexedBytes
from bfdoom.engine import GridEngine
from bfdoom.events import EventLog
from bfdoom.fixed import FixedMath
from bfdoom.routes import VICTORY

REGIONS = {
    AngularGrid: {
        "angular_ray": "DDA", "draw_view": "frame composition",
        "lookup": "trigonometric lookup", "projection_band": "perpendicular projection",
        "refresh_heading": "heading", "gap": "DDA initial gaps", "move_angular": "movement",
        "free_position": "collision", "relative_direction": "damage direction",
    },
    FixedMath: {
        "split": "division", "mul_bytes": "multiplication", "less": "comparison",
        "add": "fixed arithmetic", "signed_byte": "fixed arithmetic",
    },
    IndexedBytes: {"read": "indexed read", "write": "indexed write"},
    GridEngine: {"sample": "ray surfaces/entities", "write_view": "framebuffer output"},
    Campaign: {
        "enemy_turn": "enemy update", "render": "HUD",
        "minimap": "minimap", "read_turn": "turn input", "display_event": "event display",
    },
    EventLog: {"append": "event insertion", "present": "event traversal"},
}


def mapped_source():
    marks = []
    depth = 0

    def wrap(method, label):
        def traced(owner, *args, **kwargs):
            nonlocal depth
            chunks = owner.bf.code
            start = len(chunks)
            depth += 1
            try:
                return method(owner, *args, **kwargs)
            finally:
                if len(chunks) > start:
                    marks.append((depth, start, len(chunks), label))
                depth -= 1
        return traced

    with ExitStack() as stack:
        for cls, methods in REGIONS.items():
            for name, label in methods.items():
                stack.enter_context(patch.object(cls, name, wrap(getattr(cls, name), label)))
        game = AngularCampaign()
        game.turn_loop()
    chunks = game.bf.code
    offsets = list(accumulate(map(len, chunks), initial=0))
    categories = ["unclassified"] * len(chunks)
    calls = []
    for _, start, end, label in sorted(marks):
        if offsets[start] != offsets[end]:
            categories[start:end] = [label] * (end - start)
            calls.append(f"@{offsets[start]} {label}\n")
    regions = []
    start = 0
    for label, group in groupby(categories):
        end = start + sum(1 for _ in group)
        if offsets[start] < offsets[end]:
            regions.append(f"{offsets[start]} {offsets[end]} {label}\n")
        start = end
    return game.bf.source(), "".join(regions + calls)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--native", type=Path, help="release executable in an approved environment")
    mode.add_argument("--library", action="store_true", help="use the in-process Cargo profile test")
    parser.add_argument("--cargo", default="cargo")
    parser.add_argument("--source", default=ROOT / "doom.bf", type=Path)
    parser.add_argument("--victory", action="store_true")
    args = parser.parse_args()
    source, regions = mapped_source()
    if args.source.read_bytes() != source:
        parser.error("source does not match this version of the annotated generator")
    with TemporaryDirectory() as scratch:
        path = Path(scratch) / "regions.txt"
        path.write_text(regions, encoding="ascii")
        keys = VICTORY if args.victory else b"x"
        if args.library:
            inputs = Path(scratch) / "inputs.bin"
            inputs.write_bytes(keys)
            result = subprocess.run(
                [args.cargo, "test", "--quiet", "--release", "--locked", "--manifest-path",
                 str(ROOT / "bfvm/Cargo.toml"), "--test", "native_profile", "--", "--ignored", "--nocapture"],
                env=dict(os.environ, BFVM_PROFILE_SOURCE=str(args.source.resolve()),
                         BFVM_PROFILE_INPUT=str(inputs), BFVM_PROFILE_REGIONS=str(path)),
                capture_output=True)
            if result.returncode:
                sys.stderr.buffer.write(result.stdout + result.stderr)
                raise SystemExit(result.returncode)
            records = [line for line in result.stdout.decode("ascii").splitlines()
                       if line.startswith(("profile|", "profile_run|"))]
            if not records:
                raise RuntimeError("no profile records produced")
        else:
            result = subprocess.run([str(args.native.resolve()), "--raw", "--metrics", "--profile",
                                     str(path), str(args.source.resolve())],
                                    input=keys, capture_output=True, check=True)
            records = result.stderr.decode("ascii").splitlines()
    print(f"source_sha256={sha256(source).hexdigest()}")
    print("\n".join(records))


if __name__ == "__main__":
    main()
