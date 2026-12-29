"""Run the packaged experimental lab against the Windows D3D12 swapchain."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import json
import re
import subprocess
import sys
import tempfile
import time
from zipfile import ZipFile

from measure_ms05 import Counters, metrics
from package_environment import EXE, NAME, capture_bmp

TITLE = "Arithmetic Warfare \u2014 GPU environment preview"


def run(exe, out, name, size, fps, compiler, bindings):
    user = c.WinDLL("user32", use_last_error=True)
    find = user.FindWindowW
    find.argtypes, find.restype = [w.LPCWSTR, w.LPCWSTR], w.HWND
    post = user.PostMessageW
    post.argtypes, post.restype = [w.HWND, w.UINT, w.WPARAM, w.LPARAM], w.BOOL
    map_key = user.MapVirtualKeyW
    map_key.argtypes, map_key.restype = [w.UINT, w.UINT], w.UINT
    memory = c.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
    memory.argtypes, memory.restype = [w.HANDLE, c.POINTER(Counters), w.DWORD], w.BOOL

    def key(code, pressed):
        scan = map_key(code, 0) << 16
        if not post(window, 0x100 if pressed else 0x101, code, scan | (1 if pressed else 0xC0000001)):
            raise c.WinError(c.get_last_error())

    def tap(code):
        key(code, True)
        time.sleep(.09)
        key(code, False)

    log = out / f"{name}.log"
    flags = ["--ballistic-combat-lab", "--ballistic-compiler", "--ballistic-mp5"] if compiler else [
        "--ballistic-combat-lab", "--ballistic-armed"]
    args = [exe, *flags, "--gpu-timing", "--resolution", size, "--fps", str(fps),
            "--seconds", "15", "--no-mouse", "--bindings", bindings]
    rss = 0
    with log.open("wb") as stream, subprocess.Popen(args, cwd=exe.parent,
                                                  stdout=stream, stderr=subprocess.STDOUT) as process:
        def sample():
            nonlocal rss
            stats = Counters()
            stats.size = c.sizeof(stats)
            if memory(int(process._handle), c.byref(stats), stats.size):
                rss = max(rss, stats.peak_rss)

        def wait_for(test, seconds):
            until = time.monotonic() + seconds
            while time.monotonic() < until and process.poll() is None:
                sample()
                result = test()
                if result:
                    return result
                time.sleep(.04)
            raise RuntimeError(f"{name}: expected D3D12 state was absent. {read()[-2000:]}")

        def read():
            return log.read_text(encoding="utf8", errors="replace")

        try:
            window = wait_for(lambda: find(None, TITLE), 12)
            wait_for(lambda: "ms01_enemy_atlas_bytes=" in read(), 10)
            if compiler:
                key(ord("F"), True)
                wait_for(lambda: "BallisticDamage" in read(), 4)
                capture_bmp(window, out / f"{name}-mp5-hip.bmp")
                key(ord("B"), True)
                time.sleep(.35)
                capture_bmp(window, out / f"{name}-mp5-ads.bmp")
                key(ord("B"), False)
                key(ord("F"), False)
                key(ord("S"), True)
                time.sleep(1.15)
                key(ord("S"), False)
                capture_bmp(window, out / f"{name}-compiler-movement.bmp")
                tap(0x1B)
                capture_bmp(window, out / f"{name}-pause.bmp")
                tap(ord("R"))
                time.sleep(.5)
                # Exercise both magazine banks after the restart.
                for weapon in ("4", "5"):
                    tap(ord(weapon))
                    key(ord("F"), True)
                    time.sleep(.5)
                    key(ord("F"), False)
            else:
                for weapon in ("1", "3", "4", "5"):
                    tap(ord(weapon))
                    time.sleep(.3)
                key(ord("W"), True)
                time.sleep(1)
                key(ord("W"), False)
                tap(ord("2"))
                time.sleep(.4)
                capture_bmp(window, out / f"{name}-arsenal.bmp")
            while process.poll() is None:
                sample()
                time.sleep(.1)
            if process.returncode:
                raise RuntimeError(f"{name}: {read()[-2500:]}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    values = metrics(read())
    if int(values["gpu_pending_final"]) != 0 or int(values["gpu_frames"]) <= 0:
        raise RuntimeError(f"{name}: submission or fence drain failed")
    if compiler:
        points = set(re.findall(r"ballistic_actor tick=\d+ position=Point \{ x: (\d+), y: (\d+)", read()))
        assert len(points) > 1, f"{name}: Compiler did not move"
        assert int(values["gpu_hostility_restarts"]) > 0, f"{name}: restart missing"
    return {"label": name, "resolution": size, "target_fps": fps, "rss_peak_bytes": rss, **values}


def main(output):
    with tempfile.TemporaryDirectory() as path:
        root = Path(path)
        with ZipFile(output / f"{NAME}.zip") as package:
            assert package.testzip() is None
            package.extractall(root)
        exe = root / NAME / EXE
        controls = root / "ballistic-ci-bindings.txt"
        controls.write_text("fire=edge\nautomatic-fire=hold,f\nads=hold,b\n", encoding="ascii")
        results = []
        for name, size, fps, compiler in [
            ("compiler-540p60", "960x540", 60, True),
            ("compiler-720p60", "1280x720", 60, True),
            ("compiler-720p120", "1280x720", 120, True),
            ("armed-lab-720p60", "1280x720", 60, False),
        ]:
            results.append(run(exe, output, name, size, fps, compiler, controls))
            (output / "ballistic-metrics.json").write_text(json.dumps(results, indent=2), encoding="utf8")


if __name__ == "__main__":
    main(Path(sys.argv[1]).resolve())
