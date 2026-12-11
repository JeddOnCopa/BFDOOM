"""Benchmark Visual Evolution headlessly and capture native rasterizer output."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import platform
import struct
import subprocess
import sys
import zlib

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.realtime_routes import action, shots, ticks, walk
from bfdoom.visual import generate_visual


def png_from_ppm(source):
    magic, dimensions, maximum, pixels = source.split(b"\n", 3)
    width, height = map(int, dimensions.split())
    if magic != b"P6" or maximum != b"255" or len(pixels) != width * height * 3:
        raise ValueError("invalid native rasterizer capture")

    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    rows = b"".join(b"\0" + pixels[i:i + 3 * width] for i in range(0, len(pixels), 3 * width))
    return (b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">2I5B", width, height, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def measure(executable, captures, source, mode, count, name=None, replay=None):
    destination = captures / f"{name}.ppm" if name else "-"
    args = [str(executable), str(source), mode, str(count), str(destination)]
    if replay:
        recording = captures / f"{name}.replay"
        recording.write_bytes(replay)
        args.append(str(recording))
    result = subprocess.check_output(args, text=True, timeout=90)
    if name:
        (captures / f"{name}.png").write_bytes(png_from_ppm(destination.read_bytes()))
    return {key: int(value) for item in result.split() for key, value in [item.split("=")]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--report", type=Path, required=True)
    args = parser.parse_args()
    executable = args.executable.resolve(strict=True)
    output = ROOT / "build"
    captures = output / "visual-captures"
    captures.mkdir(parents=True, exist_ok=True)
    report = {
        "environment": platform.platform(),
        "host": "native Rust VM and production CPU rasterizer, no SDL presentation",
        "ray_count": 33,
        "samples": {},
        "artifacts": {},
    }
    artifacts = {}
    for mode, scenario in (("classic", "sandbox"), ("classic", "benchmark"),
                           ("hybrid", "sandbox"), ("hybrid", "benchmark"),
                           ("hybrid", "boss"), ("hybrid", "campaign")):
        suffix = "" if scenario == "sandbox" else f"-{scenario}"
        path = output / f"visual-evolution-{mode}{suffix}.bf"
        source = generate_visual(mode, scenario)
        if source.translate(None, b"><+-.,[]"):
            raise ValueError(f"unexpected Brainfuck byte in {path.name}")
        path.write_bytes(source)
        artifacts[mode, scenario] = path
        report["artifacts"][path.name] = {"bytes": len(source), "sha256": sha256(source).hexdigest()}
    classic = artifacts["classic", "benchmark"]
    arena = artifacts["hybrid", "benchmark"]
    lab = artifacts["hybrid", "sandbox"]
    boss = artifacts["hybrid", "boss"]
    report["samples"]["classic"] = measure(executable, captures, classic, "classic", 150)
    for width in (160, 240, 320):
        report["samples"][str(width)] = measure(executable, captures, arena, str(width), 150, f"arena-{width}")
    south = bytes([130, 64, 0])
    for name, source, replay in (
        ("passage", lab, south + walk(1, 25)),
        ("closed-door", lab, south + walk(1, 85)),
        ("pitch-up", lab, south + bytes([138, 16])),
        ("pitch-down-crouched", lab, south + bytes([137, 2, 138, 8])),
        ("melee-guard", lab, action(32) + ticks(16) + bytes([137, 1])),
        ("shotgun", arena, shots(2, 12) + walk(1, 80) + action(16) + ticks(16)),
        ("boss-arena", boss, None),
    ):
        measure(executable, captures, source, "240", 1, name, replay)
    args.report.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
