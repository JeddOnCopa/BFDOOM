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


PROFILES = {
    "realtime": (VERSION, "realtime.bf", None, ARTIFACT_SHA256, "bfsdl-release-run.md"),
    "combat": ("0.9.1", "combat-momentum-medium.bf", 32_077_192,
               "235bf6e6004b721133a08076c4d18508107a91bac214062cbe015a66635955bb",
               "bfsdl-combat-run.md"),
}


def package_release(binary, target, metadata, tree, linkage, output,
                    artifact=ROOT / "realtime.bf", profile="realtime"):
    name, signature, extension = TARGETS[target]
    version, artifact_name, size, checksum, instructions = PROFILES[profile]
    with binary.open("rb") as stream:
        if binary.name != name or stream.read(len(signature)) != signature:
            raise ValueError(f"expected the linked {target} executable named {name}")
    if (size is not None and artifact.stat().st_size != size) or digest(artifact) != checksum:
        raise ValueError(f"{artifact_name} size or SHA-256 does not match the release baseline")
    if not linkage.strip() or "sdl3.dll" in linkage.lower() or "libsdl3.so" in linkage.lower():
        raise ValueError("expected linkage evidence for an executable with bundled static SDL")
    if "not found" in linkage.lower():
        raise ValueError("the native dependency inventory reported a missing library")

    release = f"BFEngine-v{version}-{target}"
    stage = output / release
    stage.mkdir(parents=True)
    shutil.copy2(binary, stage / name)
    shutil.copyfile(artifact, stage / artifact_name)
    shutil.copyfile(ROOT / "LICENSE", stage / "LICENSE")
    shutil.copyfile(ROOT / "docs" / instructions, stage / "RUN.md")
    (stage / "NATIVE-LINKAGE.txt").write_text(linkage, encoding="utf-8")
    licenses = stage / "licenses"
    licenses.mkdir()
    dependency_notices(metadata, tree, licenses)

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
    parser.add_argument("--profile", choices=PROFILES, default="realtime")
    parser.add_argument("--artifact", type=Path, default=ROOT / "realtime.bf")
    args = parser.parse_args()
    print(package_release(args.binary, args.target,
                          json.loads(args.metadata.read_text(encoding="utf-8-sig")),
                          args.dependencies.read_text(encoding="utf-8-sig"),
                          args.linkage.read_text(encoding="utf-8-sig"), args.output,
                          args.artifact, args.profile))


if __name__ == "__main__":
    main()
