"""Check the native boss, defeat, restart and fence drain on Windows D3D12."""
import ctypes
from pathlib import Path
import subprocess
import sys
import time

from package_environment import capture_bmp


def main(binary, output):
    output.mkdir(parents=True, exist_ok=True)
    log = output / "compiler-d3d12.log"
    user = ctypes.WinDLL("user32", use_last_error=True)
    user.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user.FindWindowW.restype = ctypes.c_void_p
    user.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    user.PostMessageW.restype = ctypes.c_int
    user.MapVirtualKeyW.argtypes = [ctypes.c_uint, ctypes.c_uint]
    user.MapVirtualKeyW.restype = ctypes.c_uint
    title = "Arithmetic Warfare \u2014 GPU environment preview"
    with log.open("wb") as stream, subprocess.Popen([
        binary.resolve(), "--compiler-combat-lab", "--resolution", "960x540",
        "--fps", "60", "--no-mouse", "--seconds", "18",
    ], stdout=stream, stderr=subprocess.STDOUT) as process:
        try:
            until = time.monotonic() + 10
            window = None
            while not window and process.poll() is None and time.monotonic() < until:
                window = user.FindWindowW(None, title)
                if not window:
                    time.sleep(.05)
            if not window:
                raise RuntimeError(f"Compiler window unavailable: {log}")
            time.sleep(1)
            capture_bmp(window, output / "compiler-start.bmp")
            time.sleep(6)
            capture_bmp(window, output / "compiler-defeat.bmp")
            scan = user.MapVirtualKeyW(ord("R"), 0) << 16
            for msg, flags in [(0x100, 1), (0x101, 0xC0000001)]:
                if not user.PostMessageW(window, msg, ord("R"), scan | flags):
                    raise ctypes.WinError(ctypes.get_last_error())
            time.sleep(1)
            capture_bmp(window, output / "compiler-restart.bmp")
            if not user.PostMessageW(window, 0x10, 0, 0):
                raise ctypes.WinError(ctypes.get_last_error())
            if process.wait(timeout=10):
                raise RuntimeError(f"Compiler process failed: {log}")
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    text = log.read_text(encoding="utf-8", errors="replace")
    for expected in ("gpu_enemy_rig=AWS1", "ms01_enemy_atlas_bytes=", "gpu_pending_final=0",
                     "gpu_hostility_actors_peak=1 gpu_hostility_terminal=true gpu_hostility_restarts=1"):
        if expected not in text:
            raise RuntimeError(f"Missing {expected!r}: {log}")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
