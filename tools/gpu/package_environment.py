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

NAME = "ArithmeticWarfare-Genesis-First-Arsenal-Contact-Windows-x64"
PROFILES = {"GPU-Arsenal-60FPS": "60", "GPU-Arsenal-120FPS": "120"}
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
    return ["--native-core-preview", "--gpu-exploration", "--gpu-arsenal",
            "--resolution", "1280x720", "--fps", PROFILES[profile]]


def smoke(stage, report):
    binary = stage / EXE
    help_text = subprocess.check_output([binary, "--help"], text=True, timeout=15)
    for profile in PROFILES:
        args = command(profile)
        for arg in args:
            if arg not in help_text:
                raise ValueError(f"Unknown launch argument {arg}")
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    user32.FindWindowW.argtypes = [ctypes.c_wchar_p, ctypes.c_wchar_p]
    user32.FindWindowW.restype = ctypes.c_void_p
    user32.PostMessageW.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_size_t, ctypes.c_ssize_t]
    with subprocess.Popen(
        [binary, *command("GPU-Arsenal-60FPS"), "--seconds", "12", "--no-mouse"],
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
            capture = subprocess.run([
                "pwsh", "-NoProfile", "-File",
                str(Path(__file__).resolve().with_name("capture_arsenal.ps1")), str(window),
                str(report.with_name("arsenal-window.png").resolve()),
            ], capture_output=True, text=True, timeout=5)
            if capture.returncode:
                print(f"Runner window capture unavailable: {capture.stderr.strip()}")
            if not user32.PostMessageW(window, 0x0010, 0, 0):  # WM_CLOSE
                raise ctypes.WinError(ctypes.get_last_error())
            stdout, stderr = gpu.communicate(timeout=5)
        finally:
            if gpu.poll() is None:
                gpu.kill()
                gpu.communicate()
    status = f"Direct3D 12 arsenal exploration WM_CLOSE: exit {gpu.returncode}\n{stdout}\n{stderr}"
    print(status)
    report.write_text(status, encoding="utf-8")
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
    assets = Path("bfsdl/assets")
    data = binary.read_bytes()
    for filename in ("founder-runtime.mesh", "founder-skin.rgb",
                     "gpu/arsenal.vert.dxbc", "gpu/arsenal.frag.dxbc"):
        if (assets / filename).read_bytes() not in data:
            raise ValueError(f"Embedded asset missing: {filename}")
        print(f"Embedded asset verified: {filename}")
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
            (stage / f"Play-{profile}.bat").write_text(
                f'@echo off\npushd "%~dp0" || exit /b 1\n'
                f'"%~dp0{EXE}" {args} 2>"{profile}.log"\n'
                f'set "RESULT=%ERRORLEVEL%"\nif exist "{profile}.log" type "{profile}.log"\n'
                f'popd\nexit /b %RESULT%\n', encoding="ascii")
        (stage / "RUN.md").write_text(
            "# First Arsenal Contact\n\n"
            "Extract the ZIP and run Play-GPU-Arsenal-60FPS.bat or Play-GPU-Arsenal-120FPS.bat. "
            "Both use 1280 × 720 and request presentation limits of 60 and 120 FPS respectively.\n\n"
            "This is the Direct3D 12 exploration profile with the pistol and both anatomical hands. "
            "The pistol is equipped at startup. Keep it equipped when evaluating the viewmodel. "
            "Use movement, ADS and reload to inspect poses. Escape or closing the window exits.\n\n"
            "The map, geometry, texture and shaders are embedded. Launchers write diagnostics beside the executable.\n\n"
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
