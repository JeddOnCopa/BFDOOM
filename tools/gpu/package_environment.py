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

NAME = "ArithmeticWarfare-Genesis-THE-COMPILER-Resurrection-Preview-Windows-x64"
VFX = ("--combat-identity-preview", "--health-config", "config/health.toml", "--enemy-config", "config/enemies.toml")
PROFILES = {
    "Compiler-Combat-60FPS": ("1280x720", "60", ("--compiler-combat-lab",)),
    "Compiler-Combat-120FPS": ("1280x720", "120", ("--compiler-combat-lab",)),
    "Full-Arsenal-60FPS": ("1280x720", "60", VFX),
    "Full-Arsenal-120FPS": ("1280x720", "120", VFX),
    "Performance": ("960x540", "60", VFX),
    "Historical-No-Regen": ("960x540", "60", ("--hostility-ascension-preview",)),
    "Software-Reference": ("960x540", "60", ("--industrial-preview",)),
    "Low": ("1280x720", "60", (*VFX, "--graphics-config", "config/graphics-low.toml")),
    "Medium": ("1280x720", "60", (*VFX, "--graphics-config", "config/graphics-medium.toml")),
    "High": ("1280x720", "60", (*VFX, "--graphics-config", "config/graphics-high.toml")),
    "Ceiling-Original": ("1280x720", "60", (*VFX, "--environment-config", "config/environment-original.toml")),
    "Ceiling-125": ("1280x720", "60", (*VFX, "--environment-config", "config/environment-125.toml")),
    "Ceiling-150": ("1280x720", "60", (*VFX, "--environment-config", "config/environment-150.toml")),
    "Ceiling-175": ("1280x720", "60", (*VFX, "--environment-config", "config/environment-175.toml")),
    "Material-Animation-Study": ("1280x720", "60", (*VFX, "--enemy-material-study")),
    "Compiler-Visual-Study": ("1280x720", "60", (*VFX, "--compiler-visual-study")),
    "Exploration": ("1280x720", "60", (*VFX, "--gpu-exploration")),
}
PERFORMANCE = os.environ.get("AW_PACKAGE_MS05") == "1"
if PERFORMANCE:
    NAME = "ArithmeticWarfare-Genesis-Performance-Stability-Ascension-Preview-Windows-x64"
    PROFILES.update({
        "Performance-540p-60FPS": ("960x540", "60", VFX),
        "Performance-720p-60FPS": ("1280x720", "60", VFX),
        "Performance-720p-120FPS": ("1280x720", "120", VFX),
        "Benchmark-Exploration": ("1280x720", "60", (*VFX, "--gpu-exploration", "--gpu-timing", "--seconds", "60")),
        "Benchmark-Gunplay": ("1280x720", "60", (*VFX, "--gpu-timing", "--seconds", "60")),
        "Benchmark-Compiler": ("1280x720", "60", ("--compiler-combat-lab", "--gpu-timing", "--seconds", "60")),
    })
BALLISTIC = os.environ.get("AW_PACKAGE_BALLISTIC") == "1"
if BALLISTIC:
    NAME = "ArithmeticWarfare-Genesis-Ballistic-Ascension-Preview-Windows-x64"
    lab = ("--ballistic-combat-lab",)
    for fps in ("60", "120"):
        PROFILES[f"Historical-Compiler-{fps}FPS"] = PROFILES[f"Compiler-Combat-{fps}FPS"]
        PROFILES[f"Ballistic-Combat-{fps}FPS"] = ("1280x720", fps, lab)
        PROFILES[f"Compiler-Combat-{fps}FPS"] = ("1280x720", fps, (*lab, "--ballistic-compiler"))
    PROFILES["Ballistic-Armed"] = ("1280x720", "60", (*lab, "--ballistic-armed"))
    PROFILES["Benchmark-Ballistic"] = ("1280x720", "60", (*lab, "--ballistic-armed", "--gpu-timing", "--seconds", "60"))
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


def capture_bmp(window, destination):
    """Capture the runner desktop's composited client rectangle without startup overhead."""
    from ctypes import wintypes as w
    user = ctypes.WinDLL("user32", use_last_error=True)
    gdi = ctypes.WinDLL("gdi32", use_last_error=True)

    def bind(dll, name, result, *args):
        method = getattr(dll,name)
        method.restype, method.argtypes = result, args
        return method

    rect, origin = w.RECT(), w.POINT()
    if not bind(user,"GetClientRect",w.BOOL,w.HWND,ctypes.POINTER(w.RECT))(window,ctypes.byref(rect)):
        raise ctypes.WinError(ctypes.get_last_error())
    if not bind(user,"ClientToScreen",w.BOOL,w.HWND,ctypes.POINTER(w.POINT))(window,ctypes.byref(origin)):
        raise ctypes.WinError(ctypes.get_last_error())
    width,height = rect.right,rect.bottom
    if not (0 < width <= 4096 and 0 < height <= 4096):
        raise ValueError("Invalid client rectangle")
    acquire = bind(user,"GetDC",w.HDC,w.HWND)
    release = bind(user,"ReleaseDC",ctypes.c_int,w.HWND,w.HDC)
    create_dc = bind(gdi,"CreateCompatibleDC",w.HDC,w.HDC)
    delete_dc = bind(gdi,"DeleteDC",w.BOOL,w.HDC)
    make_bitmap = bind(gdi,"CreateCompatibleBitmap",w.HBITMAP,w.HDC,ctypes.c_int,ctypes.c_int)
    destroy = bind(gdi,"DeleteObject",w.BOOL,w.HGDIOBJ)
    select = bind(gdi,"SelectObject",w.HGDIOBJ,w.HDC,w.HGDIOBJ)
    blit = bind(gdi,"BitBlt",w.BOOL,w.HDC,ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_int,
                w.HDC,ctypes.c_int,ctypes.c_int,w.DWORD)
    pixels = bind(gdi,"GetDIBits",ctypes.c_int,w.HDC,w.HBITMAP,w.UINT,w.UINT,ctypes.c_void_p,
                  ctypes.c_void_p,w.UINT)
    dc = acquire(None)
    target = create_dc(dc)
    bitmap = make_bitmap(dc,width,height)
    try:
        if not (dc and target and bitmap):
            raise ctypes.WinError(ctypes.get_last_error())
        previous = select(target,bitmap)
        try:
            if not blit(target,0,0,width,height,dc,origin.x,origin.y,0x40CC0020):
                raise ctypes.WinError(ctypes.get_last_error())
        finally:
            select(target,previous)
        buffer = ctypes.create_string_buffer(width*height*4)
        header = struct.pack("<IiiHHIIiiII",40,width,height,1,32,0,len(buffer),0,0,0,0)
        info = ctypes.create_string_buffer(header)
        if pixels(dc,bitmap,0,height,buffer,info,0) != height:
            raise ctypes.WinError(ctypes.get_last_error())
        destination.write_bytes(struct.pack("<2sIHHI",b"BM",54+len(buffer),0,0,54)+header+buffer.raw)
    finally:
        if bitmap:
            destroy(bitmap)
        if target:
            delete_dc(target)
        if dc:
            release(None,dc)


def flash_pixels(payload):
    """Count bright amber core pixels near the muzzle in the composited frame."""
    width, height = struct.unpack_from("<ii", payload, 18)
    return sum(
        r >= 245 and ((145 <= g <= 165 and 40 <= b <= 58) or (214 <= g <= 235 and 130 <= b <= 155))
        for y in range(height * 3 // 10, height * 7 // 10, 2)
        for x in range(width * 3 // 10, width * 7 // 10, 2)
        for b, g, r, _ in (payload[54 + 4 * (y * width + x):58 + 4 * (y * width + x)],)
    )


def smoke(stage, report):
    binary = stage / EXE
    help_text = subprocess.check_output([binary, "--help"], text=True, timeout=15)
    for profile in PROFILES:
        args = command(profile)
        for arg in args:
            if arg.startswith("config/"):
                if not (stage / arg).is_file():
                    raise ValueError(f"Missing configuration {arg}")
            elif arg.startswith("--") and arg not in help_text:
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
        [binary, *command("Exploration"), "--seconds", "24", "--no-mouse"],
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
            time.sleep(3.5)
            key(window, ord("W"), True)
            time.sleep(2.45)
            key(window, ord("W"), False)
            def snapshot(name):
                try:
                    capture_bmp(window,report.with_name(name+".bmp"))
                except (OSError, ValueError, AttributeError) as error:
                    print(f"Captura auxiliar {name}: {error}")

            for slot,label in (("1","umbral"),("2","sima"),("3","linde"),("4","estrato")):
                key(window, ord(slot), True)
                time.sleep(.08)
                key(window, ord(slot), False)
                time.sleep(.50)
                snapshot(label+"-reposo")
                if slot=="3":
                    continue
                key(window, 0x12, True)
                time.sleep(.24)
                snapshot(label+"-ads")
                idle_file = report.with_name(label + "-ads.bmp")
                background = flash_pixels(idle_file.read_bytes()) if idle_file.exists() else 0
                samples = []
                key(window, ord("F"), True)
                for delay in (.015, .020, .020, .020, .020):
                    time.sleep(delay)
                    snapshot(label + "-muestra")
                    sample = report.with_name(label + "-muestra.bmp")
                    if sample.exists():
                        samples.append(sample.read_bytes())
                        sample.unlink()
                key(window, ord("F"), False)
                if samples:
                    flash = max(samples, key=flash_pixels)
                    pixels = flash_pixels(flash) - background
                    print(f"Destello visual {label}: {pixels} muestras nuevas del núcleo")
                    if pixels > 0:
                        report.with_name(label + "-disparo.bmp").write_bytes(flash)
                time.sleep(.25)
                snapshot(label + "-marcas")
                key(window, 0x12, False)
                time.sleep(.22)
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
            or float(elapsed[1]) >= 24 or "assertion" in status.lower()
            or "panicked" in status.lower() or "gpu_pending_final=0" not in stderr):
        raise ValueError("Exploration did not submit frames and close cleanly through WM_CLOSE")
    if not slots or int(slots[1],16)!=15:
        raise ValueError("D3D12 smoke must submit all four arsenal slots")
    for label in ("ads","lit"):
        mask=re.search(rf"gpu_arsenal_{label}=([0-9a-f]+)",stderr)
        if not mask or int(mask[1],16)!=11:
            raise ValueError(f"D3D12 smoke must exercise {label} for the three firearms")
    for name in ("contacts", "particles_peak", "marks_peak"):
        metric = re.search(rf"gpu_vfx_{name}=(\d+)", stderr)
        if not metric or int(metric[1]) == 0:
            raise ValueError(f"Falta actividad de efectos en D3D12: {name}")
    for resolution,rate,profile in (("960x540","60","low"),("960x540","120","medium"),("1280x720","120","high")):
        settings=["--native-core-preview",*VFX,"--graphics-config",f"config/graphics-{profile}.toml","--resolution",resolution,
                  "--fps",rate,"--seconds","6","--no-mouse"]
        probe=subprocess.run([binary,*settings],cwd=stage,text=True,capture_output=True,timeout=20,check=True)
        if "gpu_pending_final=0" not in probe.stderr or "assertion" in probe.stderr.lower():
            raise ValueError(f"GPU probe did not close cleanly: {resolution} @ {rate}")
        actor_peak = re.search(r"gpu_hostility_actors_peak=(\d+)",probe.stderr)
        if not actor_peak or int(actor_peak[1]) < 2:
            raise ValueError("El perfil de combate no presentó sus enemigos")
        with report.open("a",encoding="utf-8") as stream:
            stream.write(f"\nD3D12 {resolution} @ {rate}: exit 0\n{probe.stderr}")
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
    for filename in ("native/compiler-court.awmap", "gpu/enemy-rigs.aws", "gpu/enemy-materials.rgba", "founder-skin.rgb", "gpu/full-arsenal.awa", "gpu/full-arsenal-atlas.rgba",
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
        for path in ("movement.toml", "movement.default.toml", "graphics-low.toml", "graphics-medium.toml", "graphics-high.toml", "health.toml", "enemies.toml", "environment.toml", "environment-original.toml", "combat-identity.toml", "environment-125.toml", "environment-150.toml", "environment-175.toml"):
            shutil.copy2(Path("config") / path, stage / "config" / path)
        shutil.copy2("docs/ms02-skeletal-animation-evolution.md", stage / "MS02.md")
        shutil.copy2("docs/ms04-compiler-resurrection.md", stage / "MS04.md")
        shutil.copy2("docs/gameplay-configuration-reference.md", stage / "CONFIGURATION.md")
        for profile in PROFILES:
            args = " ".join(command(profile))
            filename = f"{profile}.bat" if profile.startswith("Benchmark-") else f"Play-{profile}.bat"
            (stage / filename).write_text(
                f'@echo off\npushd "%~dp0" || exit /b 1\n'
                f'"%~dp0{EXE}" {args} 2>"{profile}.log"\n'
                f'set "RESULT=%ERRORLEVEL%"\nif exist "{profile}.log" type "{profile}.log"\n'
                f'popd\nexit /b %RESULT%\n', encoding="ascii")
        (stage / "RUN.md").write_text(
            ("# Ballistic Ascension Preview\n\n" if BALLISTIC else "# Performance & Stability Ascension Preview\n\n" if PERFORMANCE
             else "# THE COMPILER Resurrection Preview\n\n") +
            "Abre Play-Compiler-Combat-60FPS.bat para el combate nativo. "
            "Mata al jefe y alcanza la salida para ganar. R reinicia desde pausa o resultados. "
            "Play-Compiler-Combat-120FPS.bat usa el perfil experimental.\n\n"
            "Extrae el ZIP y ejecuta Play-Full-Arsenal-60FPS.bat. El perfil 120 FPS es experimental. "
            "Play-Performance.bat usa 960 × 540; Play-Software-Reference.bat abre la referencia industrial. "
            "Los perfiles GPU abren el combate. Play-Exploration.bat permite recorrer el laboratorio sin enemigos. Play-Low.bat, Play-Medium.bat y Play-High.bat cargan sus TOML editables. Play-Historical-No-Regen.bat restaura el perfil anterior. Play-Ceiling-150.bat abre el perfil propuesto de techo ampliado. Los estudios son visuales y no incluyen combate del jefe.\n\n"
            "Empiezas con Umbral. Usa W para avanzar y recoger Sima, y 1–4 para seleccionar el arma "
            "disponible. Alt izquierdo o clic derecho activa ADS con armas de fuego. F dispara, R recarga, "
            "Escape pausa o sale de exploración. R reinicia desde pausa o resultados. X sale. Los BAT guardan diagnósticos junto al ejecutable.\n\n"
            "Los mapas, la geometría, los atlas de 512 y los shaders están embebidos. "
            "D3D12 necesita un adaptador y controlador compatibles.\n\n"
            f"Build commit: `{os.environ.get('GITHUB_SHA', 'local')}`\n", encoding="utf-8")
        if BALLISTIC:
            shutil.copy2("config/ballistics.toml", stage / "config" / "ballistics.toml")
            shutil.copy2("docs/ballistic-checkpoint-iii.md", stage / "BALLISTIC.md")
            with (stage / "RUN.md").open("a", encoding="utf8") as manual:
                manual.write("\nOpen Play-Ballistic-Combat-60FPS.bat or Play-Compiler-Combat-60FPS.bat. "
                             "Use 4 for Estrato, 5 for MP5, left mouse for automatic fire, right mouse "
                             "for ADS or guard, R for reload/restart, Escape to pause and X to exit. "
                             "See BALLISTIC.md for experiments and known limitations.\n")
        if PERFORMANCE:
            for document in ("ms05-performance-stability.md", "performance-measurement-guide.md"):
                shutil.copy2(Path("docs") / document, stage / document)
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
