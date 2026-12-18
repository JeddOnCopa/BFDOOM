"""Stage and archive an SDL release built for the current host."""

import argparse
import hashlib
import json
from pathlib import Path
import shutil
import tarfile
import zipfile


ROOT = Path(__file__).resolve().parents[1]
VERSION = "0.6.1"
ARTIFACT_SHA256 = "0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442"
TARGETS = {
    "x86_64-pc-windows-msvc": ("bfsdl.exe", b"MZ", ".zip"),
    "x86_64-unknown-linux-gnu": ("bfsdl", b"\x7fELF", ".tar.gz"),
}


def digest(path):
    checksum = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(65536), b""):
            checksum.update(chunk)
    return checksum.hexdigest()


def dependency_notices(metadata, tree, destination):
    # Cargo metadata also lists some weak optional edges. Cargo tree selects
    # the enabled normal/build dependency graph for the requested target.
    active = {
        (name, version.removeprefix("v"))
        for name, version, *_ in (line.split() for line in tree.splitlines() if line.strip())
    }
    packages = {(p["name"], p["version"]): p for p in metadata["packages"]}
    inventory = []
    copied_sdl = False
    for name, version in sorted(active):
        package = packages[(name, version)]
        if package["source"] is None:
            continue
        source = Path(package["manifest_path"]).parent
        notices = {
            path for path in source.iterdir()
            if path.is_file() and path.name.lower().startswith(("license", "copying", "notice"))
        }
        if package.get("license_file"):
            notices.add(source / package["license_file"])
        if not notices:
            raise ValueError(f"license files missing for {name} {version}")
        target = destination / f"{name}-{version}"
        target.mkdir()
        for notice in sorted(notices):
            shutil.copyfile(notice, target / notice.name)
        if name == "sdl3-src":
            shutil.copyfile(source / "SDL" / "LICENSE.txt", target / "SDL-LICENSE.txt")
            copied_sdl = True
        inventory.append(f"{name} {version} | {package['license'] or package['license_file']}")
    if not copied_sdl:
        raise ValueError("the dependency graph did not contain the bundled SDL license")
    (destination / "DEPENDENCIES.txt").write_text("\n".join(sorted(inventory)) + "\n", encoding="utf-8")


VISUAL_FILES = {
    "visual-evolution-classic.bf": (32_922_497, "40affb6bcf7cc0ee70722253157b732465642b9b077c97e45c4ff281f5bae96b"),
    "visual-evolution-hybrid.bf": (35_041_931, "b7c46af5a7a16bcd45352c0f3d122bf9a3fea45d542f64e121dc6aae648e66bd"),
    "visual-evolution-hybrid-campaign.bf": (35_044_980, "ebc731d21ef5c6873371a68386eff45be71f0a79af7bc9182547cf51cfdea9a4"),
}
NATIVE_FILES = {
    "native-evolution-game-feel.bf": (10_378_469, "234faf8ca363f3d65fa26a9eac687d40370892a9bd37b2ceeaddf1473a0a1319"),
    "native-evolution-lab.bf": (10_509_223, "68dc52e6f061fd106645cd1b60f6bdd138ec61f011147575736cff0cea4e7921"),
    "native-evolution-sandbox.bf": (10_440_468, "3564300ec7375e0623d70319d519c0158c422334ed2656c7360b690454fbc9ff"),
    "native-evolution-campaign.bf": (10_499_827, "47003ace8570fadaa76cfcc435cb726ac0465176ee7727bf06472235d357e18b"),
    "perspective-scale-classic.bf": (32_922_497, "40affb6bcf7cc0ee70722253157b732465642b9b077c97e45c4ff281f5bae96b"),
    "perspective-scale-hybrid-campaign.bf": (65_257_248, "60ebb62192799bf7b09c4da60c6dabf34947753f1f362834ba3dca4514ec8b74"),
}


NIGHTFALL_FILES = {
    "kinetic-nightfall-rifle-lab.bf": (13_054_659, "1bf6010cfcaae95e336802a7148a54ba271da9a9a5da649c85c3d371e231aba1"),
    "kinetic-spatial-continuous-campaign.bf": (11_749_889, "77aa96f9e5672ab35b98d1317d5b86a8319783a0e56d0b5207e85ca8496f16fe"),
}


FIRST_LOOK_FILES = {
    "genesis-lab-450.bf": (16_141_632, "2cd75da2dfe1ed58d63cf0c81848fb15d81927598320e755bc62b1d96c048321"),
    "genesis-lab-550.bf": (16_156_171, "5207768ee5555e160c3c41141fe0bb61a5ae4b136cb53f29a405d43f53dc6f32"),
    "genesis-lab-650.bf": (16_170_773, "dd8c22893480a3e25d38b293b86a4e55a980c505e449f8cfe195e22d22d1129f"),
    "kinetic-spatial-continuous-campaign.bf": NIGHTFALL_FILES["kinetic-spatial-continuous-campaign.bf"],
}
HOSTILITY_NAME = "ArithmeticWarfare-Genesis-Hostility-Evolution-Preview-Windows-x64"
COMBAT_INTELLIGENCE_NAME = "ArithmeticWarfare-Genesis-Combat-Intelligence-Feedback-Preview-Windows-x64"
GUNPLAY_NAME = "ArithmeticWarfare-Genesis-Gunplay-Evolution-Preview-Windows-x64"
GUNPLAY_LAB = (16_434_861, "d28a95da226d19967310ec4efc6a7d0af40def31f28435ec2b5fc586579464ca")
ARSENAL_NAME = "ArithmeticWarfare-Genesis-Arsenal-Evolution-Preview-Windows-x64"
OVERDRIVE_NAME = "ArithmeticWarfare-Genesis-Overdrive-Preview-Windows-x64"
FIRST_LOOK_NAME = "ArithmeticWarfare-Genesis-FirstLook-Windows-x64"


NATIVE_ASCENSION_NAME = "ArithmeticWarfare-Genesis-Anatomical-Ascension-Preview-Windows-x64"


def package_release(binary, target, metadata, tree, linkage, output, artifact=ROOT / "realtime.bf", visual=False, native=False, nightfall=False, genesis=False, first_look=False, overdrive=False, arsenal=False, gunplay=False, hostility=False, intelligence=False, ascension=False):
    intelligence = intelligence or ascension
    hostility = hostility or intelligence
    gunplay = gunplay or hostility
    first_look = first_look or overdrive or arsenal or gunplay
    name, signature, extension = TARGETS[target]
    if genesis or first_look:
        if target != "x86_64-pc-windows-msvc":
            raise ValueError("the Genesis distribution requires Windows x64 MSVC")
        name = "ArithmeticWarfare.exe"
    with binary.open("rb") as stream:
        if binary.name != name or stream.read(len(signature)) != signature:
            raise ValueError(f"expected the linked {target} executable named {name}")
    multiple = visual or native or nightfall or genesis or first_look
    artifacts = {"realtime.bf": (None, ARTIFACT_SHA256)}
    if gunplay:
        artifacts = {**FIRST_LOOK_FILES, "gunplay-lab-550.bf": GUNPLAY_LAB}
    elif first_look:
        artifacts = FIRST_LOOK_FILES
    elif nightfall or genesis:
        artifacts = NIGHTFALL_FILES
    elif native:
        artifacts = NATIVE_FILES
    elif visual:
        artifacts = VISUAL_FILES
    for filename, (size, checksum) in artifacts.items():
        source = artifact / filename if multiple else artifact
        if (size is not None and source.stat().st_size != size) or digest(source) != checksum:
            raise ValueError(f"{filename} size or SHA-256 does not match its checkpoint")
    if not linkage.strip() or "sdl3.dll" in linkage.lower() or "libsdl3.so" in linkage.lower():
        raise ValueError("expected linkage evidence for an executable with bundled static SDL")
    if "not found" in linkage.lower():
        raise ValueError("the native dependency inventory reported a missing library")

    if multiple and any(f"{name}.dll" in linkage.lower() for name in
                      ("vcruntime140", "vcruntime140_1", "msvcp140", "ucrtbase")):
        raise ValueError("expected static MSVC runtime linkage")
    version = "0.10.4-Nightfall" if nightfall else "0.10.3" if native else "0.10.1" if visual else VERSION
    release = f"ArithmeticWarfare-v0.10.5-{target}" if genesis else f"BFEngine-v{version}-{target}"
    if first_look:
        release = NATIVE_ASCENSION_NAME if ascension else COMBAT_INTELLIGENCE_NAME if intelligence else HOSTILITY_NAME if hostility else GUNPLAY_NAME if gunplay else ARSENAL_NAME if arsenal else OVERDRIVE_NAME if overdrive else FIRST_LOOK_NAME
    stage = output / release
    stage.mkdir(parents=True)
    shutil.copy2(binary, stage / name)
    for filename in artifacts:
        shutil.copyfile(artifact / filename if multiple else artifact, stage / filename)
    shutil.copyfile(ROOT / "LICENSE", stage / "LICENSE")
    instructions = "bfsdl-nightfall-run.md" if nightfall else "bfsdl-native-run.md" if native else "bfsdl-visual-run.md" if visual else "bfsdl-release-run.md"
    if genesis:
        instructions = "arithmetic-warfare-run.md"
    if first_look:
        instructions = "genesis-native-awakening-run.md" if ascension else "genesis-combat-intelligence-run.md" if intelligence else "genesis-hostility-evolution-run.md" if hostility else "genesis-gunplay-evolution-run.md" if gunplay else "genesis-arsenal-evolution-run.md" if arsenal else "genesis-overdrive-ii-run.md" if overdrive else "genesis-first-look-run.md"
        shutil.copyfile(ROOT / "docs" / "genesis-bindings.example.txt", stage / "bindings.example.txt")
    shutil.copyfile(ROOT / "docs" / instructions, stage / "RUN.md")
    if multiple:
        shutil.copyfile(ROOT / "bfsdl" / "ASSETS.md", stage / "ASSETS.md")
    (stage / "NATIVE-LINKAGE.txt").write_text(linkage, encoding="utf-8")
    licenses = stage / "licenses"
    licenses.mkdir()
    dependency_notices(metadata, tree, licenses)

    if ascension:
        launch = {
            "Play-Anatomical-Ascension.bat": "--industrial-preview --anatomical-preview --resolution 1280x720 --fps 60",
            "Play-Performance.bat": "--industrial-preview --anatomical-preview --resolution 960x540 --fps 60",
            "Play-120FPS.bat": "--industrial-preview --anatomical-preview --resolution 1280x720 --fps 120",
            "Play-Reference.bat": "--resolution 960x540 --fps 60",
        }
        for launcher, flags in launch.items():
            (stage / launcher).write_bytes(
                f'@echo off\r\n"%~dp0ArithmeticWarfare.exe" --native-core-preview {flags} %*\r\n'.encode("ascii")
            )
        (stage / "config").mkdir()
        (stage / "docs").mkdir()
        for filename in ("movement.toml", "movement.default.toml"):
            shutil.copyfile(ROOT / "config" / filename, stage / "config" / filename)
        for filename in ("movement-tuning-guide.md", "anatomical-runtime-preview.md"):
            shutil.copyfile(ROOT / "docs" / filename, stage / "docs" / filename)
    files = sorted(path for path in stage.rglob("*") if path.is_file())
    (stage / "SHA256SUMS").write_text(
        "".join(f"{digest(path)}  {path.relative_to(stage).as_posix()}\n" for path in files),
        encoding="ascii", newline="\n",
    )
    archive = output / f"{release}{extension}"
    if extension == ".zip":
        with zipfile.ZipFile(archive, "w", zipfile.ZIP_DEFLATED) as handle:
            for path in sorted(stage.rglob("*")):
                if path.is_file():
                    handle.write(path, path.relative_to(output).as_posix())
    else:
        with tarfile.open(archive, "w:gz") as handle:
            handle.add(stage, arcname=release)
    (output / f"{archive.name}.sha256").write_text(
        f"{digest(archive)}  {archive.name}\n", encoding="ascii", newline="\n",
    )
    return archive


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, required=True)
    parser.add_argument("--target", choices=TARGETS, required=True)
    parser.add_argument("--metadata", type=Path, required=True)
    parser.add_argument("--dependencies", type=Path, required=True)
    parser.add_argument("--linkage", type=Path, required=True)
    parser.add_argument("--output", type=Path, default=Path("dist"))
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--visual", action="store_true")
    mode.add_argument("--native", action="store_true")
    mode.add_argument("--nightfall", action="store_true")
    mode.add_argument("--genesis", action="store_true")
    mode.add_argument("--first-look", action="store_true")
    mode.add_argument("--overdrive", action="store_true")
    mode.add_argument("--arsenal-evolution", action="store_true")
    mode.add_argument("--gunplay-evolution", action="store_true")
    mode.add_argument("--hostility-evolution", action="store_true")
    mode.add_argument("--combat-intelligence", action="store_true")
    mode.add_argument("--native-ascension", action="store_true")
    parser.add_argument("--artifact", type=Path, default=ROOT / "realtime.bf")
    args = parser.parse_args()
    print(package_release(args.binary, args.target,
                          json.loads(args.metadata.read_text(encoding="utf-8-sig")),
                          args.dependencies.read_text(encoding="utf-8-sig"),
                          args.linkage.read_text(encoding="utf-8-sig"), args.output,
                          args.artifact, args.visual, args.native, args.nightfall, args.genesis, args.first_look, args.overdrive, args.arsenal_evolution, args.gunplay_evolution, args.hostility_evolution, args.combat_intelligence, args.native_ascension))


if __name__ == "__main__":
    main()
