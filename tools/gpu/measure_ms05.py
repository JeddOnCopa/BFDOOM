"""Same-runner A/B/A and real-time D3D12 endurance for the packaged executables."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import ctypes as c
from ctypes import wintypes as w
import json
import re
import subprocess
import sys
import tempfile
import time

from package_environment import NAME, EXE

BASELINE = "ArithmeticWarfare-Genesis-THE-COMPILER-Resurrection-Preview-Windows-x64"
BASELINE_SHA = "2aad012eff825c5a3a8f811f7f5b19d111cca35b686f2204cd811efa2527ad3d"
TITLE = "Arithmetic Warfare \u2014 GPU environment preview"


class Counters(c.Structure):
    _fields_ = [("size", w.DWORD), ("faults", w.DWORD)] + [
        (name, c.c_size_t) for name in (
            "peak_rss", "rss", "quota_peak_paged", "quota_paged",
            "quota_peak_nonpaged", "quota_nonpaged", "pagefile", "peak_pagefile", "private",
        )
    ]


def metrics(text):
    return dict(re.findall(r"\b([a-z][a-z0-9_]+)=(\d+(?:\.\d+)?)\b", text))


def run(exe, output, label, seconds, mode, timing):
    user = c.WinDLL("user32", use_last_error=True)
    find = user.FindWindowW
    find.argtypes, find.restype = [w.LPCWSTR, w.LPCWSTR], w.HWND
    post = user.PostMessageW
    post.argtypes, post.restype = [w.HWND, w.UINT, w.WPARAM, w.LPARAM], w.BOOL
    map_key = user.MapVirtualKeyW
    map_key.argtypes, map_key.restype = [w.UINT, w.UINT], w.UINT
    memory = c.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
    memory.argtypes, memory.restype = [w.HANDLE, c.POINTER(Counters), w.DWORD], w.BOOL

    flags = ["--native-core-preview", "--combat-identity-preview"]
    if mode == "exploration":
        flags.append("--gpu-exploration")
    if mode == "compiler":
        flags.append("--compiler-combat-lab")
    if timing:
        flags.append("--gpu-timing")
    args = [exe, *flags, "--resolution", "1280x720", "--fps", "60",
            "--seconds", str(seconds), "--no-mouse"]
    start = time.monotonic()
    log = output / f"{label}.log"
    samples = []
    deaths = 0
    restarts = 0
    with log.open("wb") as stream, subprocess.Popen(args, cwd=exe.parent, stdout=stream,
                                                    stderr=subprocess.STDOUT) as process:
        try:
            while process.poll() is None:
                elapsed = time.monotonic() - start
                if elapsed > seconds + 40:
                    raise TimeoutError(label)
                counters = Counters()
                counters.size = c.sizeof(counters)
                if memory(int(process._handle), c.byref(counters), counters.size):
                    samples.append([round(elapsed, 2), counters.rss, counters.private, counters.peak_rss])
                if mode == "compiler":
                    observed = log.read_text(encoding="utf-8", errors="replace")
                    tally = len(re.findall(r"^compiler_event tick=\d+ Defeat$", observed, re.M))
                    if tally > deaths:
                        window = find(None, TITLE)
                        if not window:
                            raise RuntimeError("Compiler window disappeared before restart")
                        scan = map_key(ord("R"), 0) << 16
                        if not (post(window, 0x100, ord("R"), scan | 1) and
                                post(window, 0x101, ord("R"), scan | 0xC0000001)):
                            raise c.WinError(c.get_last_error())
                        deaths = tally
                        restarts += 1
                time.sleep(.4)
            if process.returncode:
                raise RuntimeError(f"{label} exited {process.returncode}: {log.read_text(errors='replace')[-3000:]}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    with (output / f"{label}-rss.csv").open("w", encoding="ascii") as csv:
        csv.write("wall_s,working_set_bytes,private_bytes,peak_working_set_bytes\n")
        csv.writelines(",".join(map(str, row)) + "\n" for row in samples)
    values = metrics(log.read_text(encoding="utf-8", errors="replace"))
    assert int(values["gpu_pending_final"]) == 0
    assert float(values["gpu_elapsed_seconds"]) >= seconds
    if timing:
        assert int(values["missed"]) == sum(int(values[k]) for k in (
            "gpu_busy_frames", "gpu_deadline_misses", "gpu_swapchain_empty"))
        assert values["gpu_fences_submitted"] == values["gpu_fences_completed"] == values["gpu_frames"]
    if mode == "compiler":
        assert int(values["gpu_hostility_restarts"]) >= 2
        assert restarts >= int(values["gpu_hostility_restarts"])
    if mode == "gunplay":
        assert int(values["gpu_hostility_actors_peak"]) >= 3
    return {"case": label, "command": [Path(exe).name, *args[1:]], "process_wall_s": round(time.monotonic()-start, 3),
            "peak_rss_bytes": max((row[3] for row in samples), default=None),
            "first_sample_rss_bytes": samples[0][1] if samples else None,
            "last_sample_rss_bytes": samples[-1][1] if samples else None, **values}


def main(reference, output, sustained):
    original = reference / f"{BASELINE}.zip"
    assert sha256(original.read_bytes()).hexdigest() == BASELINE_SHA
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for archive in (original, output / f"{NAME}.zip"):
            with ZipFile(archive) as package:
                package.extractall(root)
        a, b = (root / name / EXE for name in (BASELINE, NAME))
        for name in ("movement.toml", "health.toml", "enemies.toml", "environment.toml", "combat-identity.toml"):
            assert (a.parent / "config" / name).read_bytes() == (b.parent / "config" / name).read_bytes(), name
        plan = [(a, "a-ms04", 60, "exploration", False),
                (b, "b-ms05", 60, "exploration", True),
                (a, "a-restored-ms04", 60, "exploration", False),
                (b, "gunplay-ms05", 60, "gunplay", True),
                (b, "compiler-endurance-ms05", sustained, "compiler", True)]
        report = []
        for exe, label, seconds, mode, timing in plan:
            result = run(exe, output, label, seconds, mode, timing)
            report.append(result)
            (output / "ms05-runner-results.json").write_text(json.dumps(report, indent=2), encoding="utf8")
            print(label, result["gpu_elapsed_seconds"], result["gpu_frames"], result["missed"],
                  result["peak_rss_bytes"], flush=True)


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), int(sys.argv[3]))
