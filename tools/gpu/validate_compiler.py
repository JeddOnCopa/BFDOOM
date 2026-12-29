"""Exercise the packaged D3D12 executable with Windows messages."""
import ctypes
from pathlib import Path
import re
import subprocess
import sys
import time

from package_environment import capture_bmp, EXE, NAME, PERFORMANCE
from zipfile import ZipFile


def main(binary, output):
    output.mkdir(parents=True, exist_ok=True)
    bindings = (output / "compiler-ci-controls.toml").resolve()
    bindings.write_text("fire=edge\nautomatic-fire=hold,f\n", encoding="ascii")
    user = ctypes.WinDLL("user32", use_last_error=True)
    user.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user.FindWindowW.restype = ctypes.c_void_p
    user.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    user.PostMessageW.restype = ctypes.c_int
    user.MapVirtualKeyW.argtypes = [ctypes.c_uint, ctypes.c_uint]
    user.MapVirtualKeyW.restype = ctypes.c_uint
    title = "Arithmetic Warfare \u2014 GPU environment preview"

    def post(window, msg, key=0, flags=0):
        if not user.PostMessageW(window, msg, key, flags):
            raise ctypes.WinError(ctypes.get_last_error())

    def key(window, code, down):
        scan = user.MapVirtualKeyW(code, 0) << 16
        post(window, 0x100 if down else 0x101, code, scan | (1 if down else 0xC0000001))

    def tap(window, code):
        key(window, code, True)
        time.sleep(.07)
        key(window, code, False)

    for mode in ("defeat", "victory"):
        log = output / f"compiler-{mode}-d3d12.log"

        def read():
            return log.read_text(encoding="utf-8", errors="replace")

        with log.open("wb") as stream, subprocess.Popen([
            binary.resolve(), "--compiler-combat-lab", "--resolution", "960x540",
            "--fps", "60", "--no-mouse", "--seconds", "35", "--bindings", bindings,
            *(("--gpu-timing",) if PERFORMANCE else ()),
        ], cwd=binary.parent, stdout=stream, stderr=subprocess.STDOUT) as process:
            def until(callable_, seconds=12):
                deadline = time.monotonic() + seconds
                while time.monotonic() < deadline and process.poll() is None:
                    value = callable_()
                    if value:
                        return value
                    time.sleep(.04)
                raise RuntimeError(f"{mode}: expected state not reached, see {log}\n{read()[-3000:]}")

            def seen(pattern, seconds=12):
                return until(lambda: re.search(pattern, read(), re.MULTILINE), seconds)

            try:
                window = until(lambda: user.FindWindowW(None, title))
                seen(r"compiler_gpu_device=direct3d12")
                seen(r"ms01_enemy_atlas_bytes=")
                if mode == "defeat":
                    tap(window, 0x1B)
                    paused = seen(r"compiler_pause=true tick=(\d+)").group(1)
                    time.sleep(.6)
                    capture_bmp(window, output / "compiler-pause.bmp")
                    tap(window, 0x1B)
                    assert seen(r"compiler_pause=false tick=(\d+)").group(1) == paused
                    seen(r"^compiler_event tick=\d+ Defeat$")
                    capture_bmp(window, output / "compiler-defeat.bmp")
                    tap(window, ord("R"))
                    time.sleep(.6)
                    capture_bmp(window, output / "compiler-restart.bmp")
                else:
                    capture_bmp(window, output / "compiler-start.bmp")
                    tap(window, ord("4"))
                    key(window, ord("F"), True)
                    seen(r"^compiler_event tick=\d+ Combat\(Damage ")
                    capture_bmp(window, output / "compiler-confirmed-hit.bmp")
                    seen(r"^compiler_event tick=\d+ CompilerPhaseTwo ")
                    seen(r"^compiler_event tick=\d+ Combat\(Killed ")
                    key(window, ord("F"), False)
                    key(window, ord("W"), True)
                    seen(r"^compiler_event tick=\d+ Victory$")
                    key(window, ord("W"), False)
                    time.sleep(.15)
                    capture_bmp(window, output / "compiler-victory.bmp")
                post(window, 0x10)
                if process.wait(timeout=10):
                    raise RuntimeError(f"{mode}: process failed, see {log}")
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
        restarts = int(mode == "defeat")
        for expected in ("gpu_enemy_rig=AWS1", "gpu_pending_final=0",
                         f"gpu_hostility_actors_peak=1 gpu_hostility_terminal=true gpu_hostility_restarts={restarts}"):
            if expected not in read():
                raise RuntimeError(f"Missing {expected!r}: {log}")


if __name__ == "__main__":
    destination = Path(sys.argv[1]).resolve()
    with ZipFile(destination / f"{NAME}.zip") as package:
        import tempfile
        with tempfile.TemporaryDirectory() as location:
            package.extractall(location)
            main(Path(location) / NAME / EXE, destination)
