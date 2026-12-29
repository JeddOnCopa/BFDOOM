"""Captura el estudio MS-01 con una compilación D3D12 autorizada."""
import argparse
import ctypes
from pathlib import Path
import subprocess
import time

from package_environment import capture_bmp


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ejecutable", type=Path)
    parser.add_argument("salida", type=Path)
    args = parser.parse_args()
    args.salida.mkdir(parents=True,exist_ok=True)
    user = ctypes.WinDLL("user32", use_last_error=True)
    user.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user.FindWindowW.restype = ctypes.c_void_p
    user.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    user.PostMessageW.restype = ctypes.c_int
    expected = "Arithmetic Warfare — GPU environment preview"
    cases = [
        ("color-por-cara", ["--enemy-material-reference"],150),
        ("atlas", [],150),
        ("compiler", ["--compiler-visual-study"],150),
        ("techo-a", ["--environment-config","config/environment-original.toml"],100),
        ("techo-b", ["--environment-config","config/environment-150.toml"],150),
        ("techo-a-restaurado", ["--environment-config","config/environment-original.toml"],100),
        ("techo-125", ["--environment-config","config/environment-125.toml"],125),
        ("techo-175", ["--environment-config","config/environment-175.toml"],175),
    ]
    expected_heights={100:315,125:394,150:472,175:551}
    for name, flags, percent in cases:
        command = [
            args.ejecutable.resolve(), "--native-core-preview", "--enemy-material-study",
            "--resolution", "1280x720", "--fps", "60", "--no-mouse", "--seconds", "12", *flags,
        ]
        log_file = args.salida / f"d3d12-{name}.log"
        with log_file.open("wb") as log, subprocess.Popen(command, stdout=log, stderr=subprocess.STDOUT) as process:
            try:
                deadline = time.monotonic() + 10
                handle = None
                while process.poll() is None and time.monotonic() < deadline:
                    handle = user.FindWindowW(None, expected)
                    if handle:
                        break
                    time.sleep(.05)
                if not handle:
                    raise RuntimeError(f"El estudio no abrió la ventana. Consulte {log_file}")
                time.sleep(3.5)
                capture_bmp(handle, args.salida / f"d3d12-{name}.bmp")
                if not user.PostMessageW(handle, 0x0010, 0, 0):
                    raise ctypes.WinError(ctypes.get_last_error())
                if process.wait(timeout=10):
                    raise RuntimeError(f"D3D12 terminó con error. Consulte {log_file}")
            finally:
                if process.poll() is None:
                    process.kill()
                    process.wait()
        record = log_file.read_text(encoding="utf-8", errors="replace")
        actors=1 if name=="compiler" else 4
        if f"gpu_hostility_actors_peak={actors}" not in record or "gpu_pending_final=0" not in record or "gpu_enemy_rig=AWS1" not in record:
            raise RuntimeError(f"No se verificó el estudio de cuatro modelos. Consulte {log_file}")
        if ("ms01_enemy_atlas_bytes=" in record) != (name != "color-por-cara"):
            raise RuntimeError(f"Modo de materiales inesperado. Consulte {log_file}")
        height=f"gpu_ceiling_percent={percent} gpu_ceiling_units={expected_heights[percent]}"
        if height not in record:
            raise RuntimeError(f"El motor no confirmó {height}. Consulte {log_file}")


if __name__ == "__main__":
    main()
