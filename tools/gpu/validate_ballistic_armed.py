"""Verify hostile projectile feedback using the exact published candidate."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile
import ctypes as c
from ctypes import wintypes as w
import re
import subprocess
import sys
import tempfile
import time

from package_environment import NAME, EXE, capture_bmp

EXPECTED = "a8e7b1155ed886c10e02f6e1da9664e1e3d7e7b5c2b714316c6261f565fe399a"


def main(artifact, output, expected=EXPECTED):
    output.mkdir(parents=True, exist_ok=True)
    archive = artifact / f"{NAME}.zip"
    assert sha256(archive.read_bytes()).hexdigest() == expected
    user = c.WinDLL("user32", use_last_error=True)
    find = user.FindWindowW
    find.argtypes, find.restype = [w.LPCWSTR, w.LPCWSTR], w.HWND
    post = user.PostMessageW
    post.argtypes, post.restype = [w.HWND, w.UINT, w.WPARAM, w.LPARAM], w.BOOL
    mapping = user.MapVirtualKeyW
    mapping.argtypes, mapping.restype = [w.UINT, w.UINT], w.UINT
    log = output / "armed-d3d12.log"
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        with ZipFile(archive) as package:
            package.extractall(root)
        binary = root / NAME / EXE
        with log.open("wb") as stream, subprocess.Popen([
            binary, "--ballistic-combat-lab", "--ballistic-armed",
            "--resolution", "960x540", "--fps", "60", "--gpu-timing", "--no-mouse",
            "--seconds", "16",
        ], cwd=binary.parent, stdout=stream, stderr=subprocess.STDOUT) as game:
            def read():
                return log.read_text(encoding="utf8", errors="replace")

            def wait_for(query, seconds):
                end = time.monotonic() + seconds
                while game.poll() is None and time.monotonic() < end:
                    value = query()
                    if value:
                        return value
                    time.sleep(.03)
                raise RuntimeError(read()[-3800:])

            def key(code, down):
                scan = mapping(ord(code), 0) << 16
                assert post(window, 0x100 if down else 0x101, ord(code),
                            scan | (1 if down else 0xC0000001))

            try:
                window = wait_for(lambda: find(None, "Arithmetic Warfare \u2014 GPU environment preview"), 10)
                wait_for(lambda: "ms01_enemy_atlas_bytes=" in read(), 10)
                key("W", True)
                for _ in range(28):
                    key("O", True)
                    time.sleep(.05)
                    key("O", False)
                    if "BallisticPlayerDamaged" in read():
                        break
                    time.sleep(.06)
                key("W", False)
                wait_for(lambda: "BallisticPlayerDamaged" in read(), 3)
                time.sleep(.06)
                capture_bmp(window, output / "armed-directional-impact.bmp")
                wait_for(lambda: re.search(r"^ballistic_event tick=\d+ Defeat$", read(), re.M), 6)
                time.sleep(.12)
                capture_bmp(window, output / "armed-defeat.bmp")
                key("R", True)
                time.sleep(.09)
                key("R", False)
                time.sleep(.45)
                capture_bmp(window, output / "armed-restart.bmp")
                assert post(window, 0x10, 0, 0)
                assert game.wait(timeout=10) == 0
            finally:
                if game.poll() is None:
                    game.kill()
                    game.wait()
        text = read()
        assert "emitter: EntityId(1), amount_hundredths: 2000" in text
        assert "gpu_hostility_restarts=1" in text
        assert "gpu_pending_final=0" in text


if __name__ == "__main__":
    artifact = Path(sys.argv[1]).resolve()
    expected = EXPECTED
    if sys.argv[3:] == ["--current"]:
        expected = (artifact / f"{NAME}.zip.sha256").read_text().split()[0]
    main(artifact, Path(sys.argv[2]).resolve(), expected)
