"""Package the existing inspection profile and sample the D3D12 runner."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import json
import os
import shutil
import struct
import subprocess
import tempfile
import time
from zipfile import ZIP_DEFLATED, ZipFile

from measure_ms05 import Counters, TITLE, metrics
from package_environment import EXE, capture_bmp, dependency_notices, digest, verify_pe

NAME = "ArithmeticWarfare-Genesis-First-Environmental-Contact-Preview-Windows-x64"
SCENE = "industrial-study-01.obj"
OBJ_HASH = "318239577b70f726b7cd1e1394a87be51ba2d70b5bcbf908553651c758a40252"
PROFILE = "Play-Environmental-Preview-720p-60FPS.bat"


def package(output, directory):
    stage = directory / NAME
    stage.mkdir()
    binary = Path("build") / EXE
    verify_pe(binary, (output / "native-linkage.txt").read_text(encoding="utf-8-sig"))
    shutil.copy2(binary, stage)
    shutil.copy2("LICENSE", stage)
    shutil.copytree("config", stage / "config")
    obj = Path("bfsdl/assets/environmental") / SCENE
    assert digest(obj) == OBJ_HASH
    shutil.copy2(obj, stage)
    licenses = stage / "licenses"
    licenses.mkdir()
    dependency_notices(json.loads(Path("metadata.json").read_text(encoding="utf-8")),
                       Path("dependencies.txt").read_text(encoding="utf-8"), licenses)
    (stage / PROFILE).write_text(
        '@echo off\npushd "%~dp0" || exit /b 1\n'
        f'"%~dp0{EXE}" --environmental-preview "{SCENE}" --resolution 1280x720 --fps 60 --fov 81.2 --gpu-timing --no-mouse 2>environmental-preview.log\n'
        'set "RESULT=%ERRORLEVEL%"\nif exist environmental-preview.log type environmental-preview.log\n'
        'popd\nexit /b %RESULT%\n', encoding="ascii")
    (stage / "RUN.md").write_text(
        "# Arithmetic Warfare — Genesis First Environmental Contact Preview\n\n"
        f"Build commit: `{os.environ['GITHUB_SHA']}`\n\n"
        f"Ejecuta `{PROFILE}`. Escape o cerrar la ventana termina la inspección. "
        "La cámara es fija, a 1,65 m, y usa un encuadre comparable al render de Blender. "
        "El estudio es una escena visual estática, sin colisiones ni movimiento, navegación, combate o interacción con la malla.\n\n"
        "D3D12 muestra materiales del atlas existente, vidrio opaco y sombreado del renderer industrial. "
        "Las luces, transparencias y procedurales de Blender pertenecen al estudio artístico. "
        "El objetivo de presentación es 60 FPS. El registro local queda en environmental-preview.log.\n",
        encoding="utf-8")
    shutil.copy2("docs/art/industrial-environment-study-01.md", stage / "STUDY.md")
    files = sorted(path for path in stage.rglob("*") if path.is_file())
    (stage / "SHA256SUMS").write_text("".join(
        f"{digest(path)}  {path.relative_to(stage).as_posix()}\n" for path in files
    ), encoding="ascii")
    archive = output / f"{NAME}.zip"
    with ZipFile(archive, "w", ZIP_DEFLATED) as package:
        for path in [*files, stage / "SHA256SUMS"]:
            package.write(path, path.relative_to(directory).as_posix())
    (output / f"{NAME}.zip.sha256").write_text(
        f"{digest(archive)}  {archive.name}\n{digest(binary)}  {EXE}\n", encoding="ascii")
    return archive


def run(stage, output, size):
    user = c.WinDLL("user32", use_last_error=True)
    find = user.FindWindowW
    find.argtypes, find.restype = [w.LPCWSTR, w.LPCWSTR], w.HWND
    memory = c.WinDLL("psapi", use_last_error=True).GetProcessMemoryInfo
    memory.argtypes, memory.restype = [w.HANDLE, c.POINTER(Counters), w.DWORD], w.BOOL
    args = [stage / EXE, "--environmental-preview", stage / SCENE, "--resolution", size,
            "--fps", "60", "--fov", "81.2", "--gpu-timing", "--seconds", "7", "--no-mouse"]
    log = output / f"{size}.log"
    screenshot = output / f"{size}.bmp"
    peak = 0
    captured = False
    start = time.monotonic()
    with log.open("wb") as stream, subprocess.Popen(args, cwd=output, stdout=stream,
                                                    stderr=subprocess.STDOUT) as process:
        try:
            while process.poll() is None:
                elapsed = time.monotonic() - start
                if elapsed > 25:
                    raise TimeoutError(size)
                stats = Counters()
                stats.size = c.sizeof(stats)
                if memory(int(process._handle), c.byref(stats), stats.size):
                    peak = max(peak, stats.peak_rss)
                if not captured and elapsed >= 2.:
                    window = find(None, TITLE)
                    if window and "gpu_upload_submit_wait_cpu_us=" in log.read_text(errors="replace"):
                        capture_bmp(window, screenshot)
                        captured = True
                time.sleep(.1)
        finally:
            if process.poll() is None:
                process.kill()
                process.wait()
    log_text = log.read_text(encoding="utf-8", errors="replace")
    if process.returncode or not captured:
        raise RuntimeError(f"{size}: {log_text[-3000:]}")
    data = screenshot.read_bytes()
    width, height = struct.unpack_from("<ii", data, 18)
    assert data[:2] == b"BM" and f"{width}x{abs(height)}" == size
    # Reject a constant clear frame. Visual inspection separately evaluates occlusion.
    pixels = data[struct.unpack_from("<I", data, 10)[0]:]
    assert len(set(pixels[::97])) > 24
    values = metrics(log_text)
    assert values["environmental_objects"] == "133"
    assert values["vertices"] == "18324" and values["vertex_bytes"] == "439776"
    assert int(values["gpu_frames"]) > 0 and values["gpu_pending_final"] == "0"
    assert values["gpu_fences_submitted"] == values["gpu_fences_completed"] == values["gpu_frames"]
    return {"resolution": size, "target_fps": 60, "peak_rss_bytes": peak,
            "static_draw_calls_per_frame": 1,
            "submissions_per_second": int(values["gpu_frames"]) / float(values["gpu_elapsed_seconds"]),
            **values}


def main():
    output = Path("dist").resolve()
    with tempfile.TemporaryDirectory() as scratch:
        root = Path(scratch)
        archive = package(output, root)
        extracted = root / "extracted"
        with ZipFile(archive) as package_file:
            assert package_file.testzip() is None
            package_file.extractall(extracted)
        stage = extracted / NAME
        for line in (stage / "SHA256SUMS").read_text(encoding="ascii").splitlines():
            expected, path = line.split("  ", 1)
            assert digest(stage / path) == expected
        evidence = []
        for size in ("960x540", "1280x720"):
            evidence.append(run(stage, output, size))
            (output / "environmental-metrics.json").write_text(
                json.dumps(evidence, indent=2), encoding="utf-8")


if __name__ == "__main__":
    main()
