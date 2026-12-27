"""Capture the D3D12 window after authoritative damage in the validation binary."""
import ctypes
import os
from pathlib import Path
import re
import subprocess
import time

from package_environment import capture_bmp


def main():
    binary = Path("build/HitmarkerValidation.exe").resolve()
    output = Path("dist").resolve()
    output.mkdir(exist_ok=True)
    user = ctypes.WinDLL("user32", use_last_error=True)
    user.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user.FindWindowW.restype = ctypes.c_void_p
    user.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    user.PostMessageW.restype = ctypes.c_int
    stem = "Arithmetic Warfare — GPU environment preview"
    table = []
    for weapon, slot in (("umbral",0), ("sima",1), ("estrato",3), ("linde",2)):
        for stance in (("hip",) if slot == 2 else ("hip","ads")):
            for variant in ("original","regresion","reducido"):
                name = f"hitmarker-{weapon}-{stance}-{variant}"
                log = output / f"{name}.log"
                env = {**os.environ, "AW_HITMARKER_WEAPON": weapon, "AW_HITMARKER_VARIANT": variant}
                if stance == "ads":
                    env["AW_HITMARKER_ADS"] = "1"
                with log.open("wb") as stream, subprocess.Popen(
                    [binary,"--native-core-preview","--combat-identity-preview","--resolution","960x540",
                     "--fps","60","--seconds","14","--no-mouse"],
                    stdout=stream, stderr=subprocess.STDOUT, env=env
                ) as process:
                    try:
                        deadline = time.monotonic() + 20
                        confirmation = None
                        while process.poll() is None and time.monotonic() < deadline:
                            text = log.read_text(encoding="utf-8", errors="replace")
                            confirmation = re.search(r"hitmarker_confirmed slot=(\d+) ads=([\d.]+) scale=([\d.]+)", text)
                            if confirmation:
                                break
                            time.sleep(0.05)
                        if not confirmation or int(confirmation[1]) != slot:
                            raise RuntimeError(f"{name}: authoritative damage missing\n{text}")
                        if stance == "ads" and float(confirmation[2]) < 0.90:
                            raise RuntimeError(f"{name}: ADS did not reach its hidden-reticle state")
                        time.sleep(0.22)
                        window = user.FindWindowW(None, stem)
                        if not window:
                            raise RuntimeError(f"{name}: no D3D12 window")
                        capture_bmp(window, output / f"{name}.bmp")
                        if not user.PostMessageW(window, 0x0010, 0, 0):
                            raise ctypes.WinError(ctypes.get_last_error())
                        if process.wait(timeout=5):
                            raise RuntimeError(f"{name}: D3D12 shutdown failed")
                        table.append((weapon, stance, variant, confirmation[3]))
                    finally:
                        if process.poll() is None:
                            process.kill()
                            process.wait()
    (output/"hitmarker-factors.csv").write_text("arma,pose,variante,factor\n"+
        "".join(",".join(row)+"\n" for row in table), encoding="utf-8")


if __name__ == "__main__":
    main()
