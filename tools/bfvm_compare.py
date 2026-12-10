"""Compare both reference VMs with BFVM using the same bytes and tape size."""

import argparse
from dataclasses import fields, is_dataclass
from hashlib import sha256
import json
from math import ceil
import os
import platform
from pathlib import Path
import random
import re
from statistics import median
import struct
import subprocess
import sys
from tempfile import TemporaryDirectory
from time import perf_counter_ns

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from bfdoom.routes import DEFEAT, INTRO, VICTORY
from bfdoom import realtime_routes
from bfdoom.vm import compile_source, run
from tests.test_angular import Lab

CELLS = 30_000
FRAME_END = b"X quit\n"
# Stop before leaving the intro after defeating the sentries. The next 255
# commands step through every other heading from that exact camera position.
SWEEP_SETUP = INTRO.partition(b"r")[0]
SWEEP_INPUT = SWEEP_SETUP + b"]" * 255 + b"x"


def retained_size(program):
    """Object storage retained by a compiled program, excluding interpreter RSS."""
    seen = set()

    def walk(value):
        identity = id(value)
        if identity in seen:
            return 0
        seen.add(identity)
        size = sys.getsizeof(value)
        if isinstance(value, (list, tuple)):
            size += sum(map(walk, value))
        elif isinstance(value, dict):
            size += sum(walk(key) + walk(item) for key, item in value.items())
        elif is_dataclass(value):
            size += sys.getsizeof(value.__dict__)
            size += sum(walk(getattr(value, field.name)) for field in fields(value))
        return size

    return walk(program)


def python_reference(source, inputs, optimize, *, count_dispatches=True):
    stamp = perf_counter_ns()
    program = compile_source(source, optimize=optimize)
    compile_ns = perf_counter_ns() - stamp
    output = bytearray()
    stream = iter(inputs)
    frames = []
    state = []
    before_tape = previous = started = perf_counter_ns()

    def ready():
        nonlocal previous, started
        previous = started = perf_counter_ns()

    def write(byte):
        nonlocal previous
        output.append(byte)
        if byte == FRAME_END[-1] and output.endswith(FRAME_END):
            now = perf_counter_ns()
            frames.append(now - previous)
            previous = now

    tape = run(program, lambda: next(stream, None), write, tape_size=CELLS,
               max_steps=(1 << 62) if count_dispatches else None, on_finish=lambda *values: state.extend(values), on_ready=ready)
    elapsed = perf_counter_ns() - started
    return bytes(output), struct.pack("<Q", state[0]) + tape, {
        "compile_ns": compile_ns, "init_ns": started - before_tape, "run_ns": elapsed,
        "dispatches": state[1] if count_dispatches else None, "retained_bytes": retained_size(program) + sys.getsizeof(tape),
        "ir_ops": len(program), "frame_ns": frames,
    }


def all_headings():
    game = Lab()
    bf = game.bf
    with bf.scratch(5) as active:
        correction, surface, marker, band = range(active + 1, active + 5)
        bf.set(correction, 64)
        bf.go(active)
        bf.emit(",")
        with bf.loop(active):
            bf.go(game.angle)
            bf.emit(",")
            game.angular_ray(game.angle, correction, surface, marker, band)
            for cell in (surface, band, game.target, marker):
                bf.output(cell)
            bf.go(active)
            bf.emit(",")
    return bf.source(), bytes(value for angle in range(256) for value in (1, angle))


def cases(full):
    yield "eof-wrap", b"-.,.+.,.>", b"\xff"
    yield "nested", b"++[>+++[>++<-]<-]>>.[->+>++<<]>.>.", b""
    yield "zero-loop", b"[<]+++++[+]..", b""
    yield "scan", b"+>+>+<<[>].<.", b""
    rng = random.Random(0xBF041)
    for index in range(48):
        pointer = 0
        source = bytearray(b",[->+<]")
        for _ in range(20):
            target = rng.randrange(8)
            source.extend((b">" if target > pointer else b"<") * abs(target - pointer))
            pointer = target
            opcode = rng.choice((b"+", b"-", b",.", b"[-]", b"[+]", b"."))
            source.extend(opcode * (rng.randrange(1, 37) if opcode in (b"+", b"-") else 1))
        yield f"random-{index:02}", bytes(source), rng.randbytes(8)
    source, inputs = all_headings()
    yield "angles-256", source, inputs
    artifact = (ROOT / "doom.bf").read_bytes()
    yield "first", artifact, b"x"
    if full:
        yield "idle", artifact, b"....x"
        yield "motion", artifact, b"wecwsx"
        yield "oblique", artifact, b"eee....x"
        yield "victory", artifact, VICTORY
        yield "defeat", artifact, DEFEAT


def render_cases():
    artifact = (ROOT / "doom.bf").read_bytes()
    yield "render-256", artifact, SWEEP_INPUT
    yield "victory", artifact, VICTORY
    yield "defeat", artifact, DEFEAT


def validate_sweep(output):
    # The BF output records the heading used to render the view.
    frames = output.split(b"\x0c")[1:]
    expected = [0] * len(SWEEP_SETUP) + list(range(256))
    angles = [re.search(rb"\bANGLE (\d+)\b", frame) for frame in frames]
    if any(angle is None for angle in angles) or [int(angle[1]) for angle in angles] != expected:
        raise AssertionError("expected all 256 headings in order, without an early exit")
    if b"DEFEAT" in output or b"VICTORY" in output:
        raise AssertionError("the sweep must stay in the intro")



def cli_native(executable, path, source, inputs):
    (path / "program.bf").write_bytes(source)
    state = path / "state.bin"
    result = subprocess.run([str(executable), "--raw", "--cells", str(CELLS), "--state", str(state),
                             "--metrics", "--frame-end", FRAME_END.hex(), str(path / "program.bf")],
                            input=inputs, capture_output=True, check=True)
    lines = result.stderr.decode("ascii").splitlines()
    metrics = {key: int(value) for key, value in (field.split("=") for field in lines[0].split())}
    metrics["frame_ns"] = [int(n) for n in lines[1].partition("=")[2].split(",") if n]
    return result.stdout, state.read_bytes(), metrics


def pack(bundle, name, source, inputs, output, state):
    for data in (name.encode("ascii"), source, inputs, output, state):
        bundle.write(struct.pack("<Q", len(data)))
        bundle.write(data)


def summarized(metrics, workload=""):
    samples = metrics.pop("frame_ns", [])
    if workload.split(".")[0] == "render-256":
        if len(samples) != len(SWEEP_SETUP) + 256:
            raise AssertionError("heading sweep has an unexpected number of frame timings")
        samples = samples[-256:]
        metrics["angle_frame_ns"] = samples
    frames = sorted(samples)
    if frames:
        middle = median(frames) / 1e6
        metrics.update(frames=len(frames), median_ms=middle,
                       p95_ms=frames[ceil(.95 * len(frames)) - 1] / 1e6,
                       max_ms=frames[-1] / 1e6, theoretical_fps=1000 / middle if middle else None)
    return metrics


def main():
    global FRAME_END
    parser = argparse.ArgumentParser(description=__doc__)
    transport = parser.add_mutually_exclusive_group(required=True)
    transport.add_argument("--native", type=Path, help="release executable in an approved environment")
    transport.add_argument("--library", action="store_true",
                           help="test native library in Cargo's harness, without launching the CLI")
    parser.add_argument("--cargo", default="cargo")
    suite = parser.add_mutually_exclusive_group()
    suite.add_argument("--full", action="store_true")
    suite.add_argument("--render-benchmark", action="store_true",
                       help="benchmark the shipped 256-view sweep and both campaign routes")
    suite.add_argument("--realtime", action="store_true",
                       help="validate the fixed-step realtime artifact and benchmark a replay")
    parser.add_argument("--include-plain", action="store_true",
                        help="also time the conventional VM in the renderer benchmark")
    parser.add_argument("--report", type=Path)
    parser.add_argument("--repeat", type=int, default=1)
    parser.add_argument("--only", action="append", metavar="CASE",
                        help="compare only matching case names (may be repeated)")
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("--repeat must be positive")
    if args.include_plain and not args.render_benchmark:
        parser.error("--include-plain is for the renderer benchmark")
    workloads = render_cases() if args.render_benchmark else cases(args.full)
    compare_plain = not args.render_benchmark or args.include_plain
    if args.realtime:
        FRAME_END = b"\x1e"
        realtime = (ROOT / "realtime.bf").read_bytes()
        workloads = [
            ("realtime-equivalence", realtime, bytes([129, 9, 128, 3, 132, 1, 128, 1, 133, 134])),
            ("realtime-render", realtime, bytes([129, 32]) + bytes([128, 2, 133]) * 90),
            ("realtime-ticks", realtime, bytes([129, 9]) + bytes([128, 2]) * 90),
            ("realtime-victory", realtime, realtime_routes.VICTORY),
            ("realtime-defeat", realtime, realtime_routes.DEFEAT),
        ]
    measurements = {}
    with TemporaryDirectory() as scratch:
        path = Path(scratch)
        if args.native:
            try:
                subprocess.run([str(args.native.resolve()), "--help"], capture_output=True, check=True)
            except OSError as error:
                parser.exit(2, f"Native launch unavailable: {error}. No differential result was produced.\n")
        bundle_path = path / "cases.bin"
        with bundle_path.open("wb") as bundle:
            for name, source, inputs in workloads:
                if args.only and name not in args.only:
                    continue
                for sample in range(args.repeat):
                    label = f"{name}.{sample + 1}" if args.repeat > 1 else name
                    optimized = python_reference(source, inputs, True,
                                                 count_dispatches=not args.render_benchmark)
                    if name == "render-256":
                        validate_sweep(optimized[0])
                    if name in ("realtime-victory", "realtime-defeat"):
                        ending = name.split("-")[1].upper().encode("ascii") + b"\n"
                        if not optimized[0].endswith(ending):
                            raise AssertionError(f"{label}: campaign outcome is unexpected")
                    if args.render_benchmark and name != "render-256":
                        ending, frames = {"victory": (b"VICTORY\n", 75),
                                          "defeat": (b"DEFEAT\n", 60)}[name]
                        if not optimized[0].endswith(ending) or len(optimized[2]["frame_ns"]) != frames:
                            raise AssertionError(f"{label}: campaign outcome or frame count is unexpected")
                    row = {"source_sha256": sha256(source).hexdigest(),
                           "input_sha256": sha256(inputs).hexdigest(),
                           "output_sha256": sha256(optimized[0]).hexdigest(),
                           "state_sha256": sha256(optimized[1]).hexdigest(),
                           "python_optimized": summarized(optimized[2], name)}
                    if compare_plain and name not in ("realtime-render", "realtime-ticks"):
                        plain = python_reference(source, inputs, False,
                                                 count_dispatches=not args.render_benchmark)
                        if plain[:2] != optimized[:2]:
                            raise AssertionError(f"{label}: Python reference VMs disagree")
                        row["python_plain"] = summarized(plain[2], name)
                    if args.native:
                        native = cli_native(args.native.resolve(), path, source, inputs)
                        if native[:2] != optimized[:2]:
                            raise AssertionError(f"{label}: native output, tape or pointer differs")
                        row["rust_cli"] = summarized(native[2], name)
                    else:
                        pack(bundle, label, source, inputs, optimized[0], optimized[1])
                    measurements[label] = row
                    print(f"{label}: reference complete"
                          + ("; Rust CLI agrees" if args.native else ""), flush=True)
        if not measurements:
            parser.error("no requested cases matched")
        if args.library:
            result = subprocess.run(
                [args.cargo, "test", "--quiet", "--release", "--locked",
                 "--manifest-path", str(ROOT / "bfvm/Cargo.toml"), "--test", "differential",
                 "--", "--ignored", "--nocapture"],
                env=dict(os.environ, BFVM_CASES=str(bundle_path), BFVM_FRAME_END=FRAME_END.hex()),
                capture_output=True, text=True)
            if result.returncode:
                sys.stderr.write(result.stdout + result.stderr)
                raise SystemExit(result.returncode)
            for line in result.stdout.splitlines():
                if not line.startswith("native|"):
                    continue
                _, name, values, frames = line.split("|")
                row = {field.split("=")[0]: int(field.split("=")[1]) for field in values.split()}
                row["frame_ns"] = [int(n) for n in frames.split(",") if n]
                measurements[name]["rust_library"] = summarized(row, name)
            if not all("rust_library" in row for row in measurements.values()):
                raise RuntimeError("incomplete Rust harness evidence")
            print(f"{len(measurements)} cases matched in the Rust library harness.", flush=True)
    if args.report:
        if args.render_benchmark or args.realtime:
            measurements = {
                "environment": {"platform": platform.platform(), "machine": platform.machine(),
                                "logical_cpus": os.cpu_count(), "python": platform.python_version()},
                "transport": "cli" if args.native else "cargo-release-library",
                "includes_conventional_python": compare_plain,
                "cases": measurements,
            }
        args.report.write_text(json.dumps(measurements, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
