"""Package the isolated Windows GPU environment validation build."""
import ctypes
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
from zipfile import ZIP_DEFLATED, ZipFile
import json

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from package_bfsdl import dependency_notices, digest

NAME = "ArithmeticWarfare-Genesis-GPU-Environment-Preview-Windows-x64"
PROFILES = {
    "GPU-60FPS": ("--gpu-preview", "60"),
    "GPU-120FPS": ("--gpu-preview", "120"),
    "Software-Reference": ("--industrial-preview", "60"),
    "Explore-GPU-60FPS": ("--gpu-exploration", "60"),
    "Explore-GPU-120FPS": ("--gpu-exploration", "120"),
}
EXE = "ArithmeticWarfare.exe"


def verify_pe(binary, linkage):
    data = binary.read_bytes()
    offset = struct.unpack_from("<I", data, 60)[0]
    if data[:2] != b"MZ" or data[offset:offset + 6] != b"PE\0\0d\x86":
        raise ValueError("Expected Windows x64 PE")
    if not linkage.strip() or re.search(
        r"\b(?:SDL3|vcruntime140(?:_1)?|msvcp140|ucrtbase)\.dll\b",
        linkage, re.IGNORECASE,
    ):
        raise ValueError("Expected static SDL3 and MSVC runtime")


def command(profile):
    flag, rate = PROFILES[profile]
    return ["--native-core-preview", flag, "--resolution", "1280x720", "--fps", rate]


def smoke(stage, report):
    binary = stage / EXE
    help_text = subprocess.check_output([binary, "--help"], text=True, timeout=15)
    for profile in PROFILES:
        args = command(profile)
        for arg in args:
            if arg not in help_text:
                raise ValueError(f"Unknown launch argument {arg}")
    dummy = {**os.environ, "SDL_VIDEODRIVER": "dummy", "SDL_RENDER_DRIVER": "software"}
    result = subprocess.run([binary, *command("Software-Reference"), "--seconds", "2", "--no-mouse"],
                            cwd=stage, env=dummy, text=True, capture_output=True, timeout=30)
    result.check_returncode()
    report.write_text(f"Software SDL dummy: exit 0\n{result.stdout}\n{result.stderr}", encoding="utf-8")
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user32.FindWindowW.restype = ctypes.c_void_p
    user32.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    with subprocess.Popen(
        [binary, *command("Explore-GPU-60FPS"), "--seconds", "12", "--no-mouse"],
        cwd=stage, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
    ) as gpu:
        deadline = time.monotonic() + 8
        window = None
        while not window and gpu.poll() is None and time.monotonic() < deadline:
            window = user32.FindWindowW(None, "Arithmetic Warfare — GPU environment preview")
            if not window:
                time.sleep(0.1)
        try:
            if not window:
                raise ValueError("Exploration window not found")
            time.sleep(2)
            if not user32.PostMessageW(window, 0x0010, 0, 0):  # WM_CLOSE
                raise ctypes.WinError(ctypes.get_last_error())
            stdout, stderr = gpu.communicate(timeout=5)
        finally:
            if gpu.poll() is None:
                gpu.kill()
                gpu.communicate()
    status = f"Direct3D 12 exploration WM_CLOSE: exit {gpu.returncode}\n{stdout}\n{stderr}"
    print(status)
    with report.open("a", encoding="utf-8") as stream:
        stream.write(status)
    frames = re.search(r"^gpu_frames=(\d+)\b", stderr, re.MULTILINE)
    elapsed = re.search(r"gpu_elapsed_seconds=([0-9.]+)", stderr)
    if (gpu.returncode or not frames or int(frames[1]) == 0 or not elapsed
            or float(elapsed[1]) >= 12 or "assertion" in status.lower()
            or "panicked" in status.lower() or "gpu_pending_final=0" not in stderr):
        raise ValueError("Exploration did not submit frames and close cleanly through WM_CLOSE")


def main():
    binary = Path("build") / EXE
    linkage = Path("native-linkage.txt").read_text(encoding="utf-8-sig")
    verify_pe(binary, linkage)
    output = Path("dist")
    output.mkdir(exist_ok=True)
    archive = output / f"{NAME}.zip"
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        stage = root / NAME
        stage.mkdir()
        shutil.copy2(binary, stage / EXE)
        shutil.copy2("LICENSE", stage / "LICENSE")
        licenses = stage / "licenses"
        licenses.mkdir()
        dependency_notices(json.loads(Path("metadata.json").read_text(encoding="utf-8")),
                           Path("dependencies.txt").read_text(encoding="utf-8"), licenses)
        (stage / "config").mkdir()
        for path in ("movement.toml", "movement.default.toml"):
            shutil.copy2(Path("config") / path, stage / "config" / path)
        for profile in PROFILES:
            args = " ".join(command(profile))
            (stage / (f"{profile}.bat" if profile.startswith("Explore-") else f"Play-{profile}.bat")).write_text(
                f'@echo off\npushd "%~dp0" || exit /b 1\n'
                f'"%~dp0{EXE}" {args} 2>"{profile}.log"\n'
                f'set "RESULT=%ERRORLEVEL%"\nif exist "{profile}.log" type "{profile}.log"\n'
                f'popd\nexit /b %RESULT%\n', encoding="ascii")
        (stage / "RUN.md").write_text(
            "# GPU Environment Preview\n\n"
            "Extract the whole ZIP and run a Play BAT. All launchers use 1280x720. "
            "GPU-60FPS and GPU-120FPS request presentation limits of 60 and 120 FPS. "
            "Simulation runs at 60 Hz. The Software-Reference BAT uses 60 FPS.\n\n"
            "GPU mode enters Gunplay Lab directly, renders the industrial environment with "
            "Direct3D 12 and depth testing, and needs a supported adapter and driver. Software mode "
            "enters the same Gunplay Lab. The software profile also "
            "shows weapons, HUD, enemies and effects. Materials, lighting and framing may differ.\n\n"
            "The Explore BAT files load the same environment without enemies or terminal states. "
            "Escape or closing the window exits exploration. The Play BAT files retain standard gameplay.\n\n"
            "Map, textures and shaders are embedded. The BAT files save stderr as a profile log "
            "beside the executable. GPU timings are CPU-side preparation, submission and synchronization "
            "measurements. Escape pauses and X exits the GPU profile.\n\n"
            f"Build commit: `{os.environ.get('GITHUB_SHA', 'local')}`\n", encoding="utf-8")
        entries = {p.relative_to(stage).as_posix(): digest(p) for p in sorted(stage.rglob("*")) if p.is_file()}
        (stage / "SHA256SUMS").write_text(
            "".join(f"{sha}  {name}\n" for name, sha in entries.items()), encoding="ascii")
        with ZipFile(archive, "w", ZIP_DEFLATED) as package:
            for path in sorted(stage.rglob("*")):
                if path.is_file():
                    package.write(path, path.relative_to(root))
        with ZipFile(archive) as package:
            if package.testzip():
                raise ValueError("ZIP CRC check failed")
            package.extractall(root / "extracted")
        extracted = root / "extracted" / NAME
        for name, sha in entries.items():
            if digest(extracted / name) != sha:
                raise ValueError(f"SHA-256 mismatch for {name}")
        smoke(extracted, output / "startup-validation.txt")
    (output / f"{NAME}.zip.sha256").write_text(
        f"{digest(archive)}  {archive.name}\n{digest(binary)}  {EXE}\n", encoding="ascii")
    print("Verified archive and extracted content", archive)


if __name__ == "__main__":
    main()
