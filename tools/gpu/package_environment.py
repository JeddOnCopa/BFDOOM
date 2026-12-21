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

NAME = "ArithmeticWarfare-Genesis-Full-Arsenal-Contact-Windows-x64"
PROFILES = {
    "Full-Arsenal-60FPS": ("1280x720", "60", ("--arsenal-ascension-preview",)),
    "Full-Arsenal-120FPS": ("1280x720", "120", ("--arsenal-ascension-preview",)),
    "Performance": ("960x540", "60", ("--arsenal-ascension-preview",)),
    "Software-Reference": ("960x540", "60", ("--industrial-preview",)),
    "Exploration": ("1280x720", "60", ("--arsenal-ascension-preview", "--gpu-exploration")),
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
    size, fps, flags = PROFILES[profile]
    return ["--native-core-preview", *flags, "--resolution", size, "--fps", fps]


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
    user32.MapVirtualKeyW.argtypes = [ctypes.c_uint, ctypes.c_uint]
    user32.MapVirtualKeyW.restype = ctypes.c_uint

    def key(window, virtual, pressed):
        scan = user32.MapVirtualKeyW(virtual, 0)
        flags = (scan << 16) | 1
        if not pressed:
            flags |= 0xC0000000
        message = 0x0100 if pressed else 0x0101
        if not user32.PostMessageW(window, message, virtual, flags):
            raise ctypes.WinError(ctypes.get_last_error())

    with subprocess.Popen(
        [binary, *command("Full-Arsenal-60FPS"), "--seconds", "18", "--no-mouse"],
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
            time.sleep(1.3)
            key(window, ord("W"), True)
            time.sleep(1.04)
            key(window, ord("W"), False)
            for slot in ("2", "3", "4"):
                key(window, ord(slot), True)
                time.sleep(.09)
                key(window, ord(slot), False)
                time.sleep(.48)
            key(window, ord("F"), True)
            time.sleep(.08)
            key(window, ord("F"), False)
            key(window, 0x12, True)  # Left Alt with mapped scan code.
            time.sleep(.25)
            try:
                capture = subprocess.run([
                    "pwsh", "-NoProfile", "-File",
                    str(Path(__file__).resolve().with_name("capture_arsenal.ps1")), str(window),
                    str(report.with_name("arsenal-window.png").resolve()),
                ], capture_output=True, text=True, timeout=7)
                if capture.returncode:
                    print(f"Runner window capture unavailable: {capture.stderr.strip()}")
            except subprocess.TimeoutExpired:
                print("Runner window capture timed out")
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
    slots = re.search(r"gpu_arsenal_slots=([0-9a-f]+)", stderr)
    elapsed = re.search(r"gpu_elapsed_seconds=([0-9.]+)", stderr)
    if (gpu.returncode or not frames or int(frames[1]) == 0 or not elapsed
            or float(elapsed[1]) >= 18 or "assertion" in status.lower()
            or "panicked" in status.lower() or "gpu_pending_final=0" not in stderr):
        raise ValueError("Exploration did not submit frames and close cleanly through WM_CLOSE")
    if not slots or int(slots[1], 16) != 15:
        raise ValueError("D3D12 smoke must submit all four arsenal slots")
    dummy = {**os.environ, "SDL_VIDEODRIVER": "dummy", "SDL_RENDER_DRIVER": "software"}
    result = subprocess.run([binary, *command("Software-Reference"), "--seconds", "2", "--no-mouse"],
                            cwd=stage, env=dummy, text=True, capture_output=True, timeout=15, check=True)
    with report.open("a", encoding="utf-8") as stream:
        stream.write(f"Software SDL dummy: exit 0\n{result.stderr}")


def main():
    binary = Path("build") / EXE
    linkage = Path("native-linkage.txt").read_text(encoding="utf-8-sig")
    verify_pe(binary, linkage)
    assets = Path("bfsdl/assets")
    data = binary.read_bytes()
    for filename in ("founder-skin.rgb", "gpu/full-arsenal.awa", "gpu/full-arsenal-atlas.rgba",
                     "gpu/full_arsenal.vert.dxbc", "gpu/full_arsenal.frag.dxbc"):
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
            "# First Full Arsenal Contact\n\n"
            "Extrae el ZIP y ejecuta Play-Full-Arsenal-60FPS.bat. El perfil 120 FPS es experimental. "
            "Play-Performance.bat usa 960 × 540; Play-Software-Reference.bat abre la referencia industrial. "
            "Play-Exploration.bat invoca explícitamente la exploración, que también usan los perfiles Full Arsenal.\n\n"
            "Empiezas con Umbral. Usa W para avanzar y recoger Sima, y 1–4 para seleccionar el arma "
            "disponible. Alt izquierdo o clic derecho activa ADS con armas de fuego. F dispara, R recarga, "
            "Escape sale del perfil de exploración. Los BAT guardan diagnósticos junto al ejecutable.\n\n"
            "Los mapas, la geometría, los atlas de 512 y los shaders están embebidos. "
            "D3D12 necesita un adaptador y controlador compatibles.\n\n"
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
