"""Compare the approved and configurable native cores on the Windows runner."""
import hashlib
import io
from pathlib import Path
import subprocess
import tempfile
import zipfile

ROOT = Path(__file__).resolve().parents[1]
TARGET = "x86_64-pc-windows-msvc"
BASE = "c74f3c3face090e7a8566c0c8bf48e1e348d677b"
RUST = ["rustc", "+stable", "--edition", "2021", "--target", TARGET,
        "-C", "target-feature=+crt-static", "-O"]


def run():
    dependencies = ROOT / "bfsdl" / "target" / TARGET / "release"
    libraries = list(dependencies.rglob("libbfvm-*.rlib"))
    if not libraries:
        raise FileNotFoundError(f"BFVM library missing under {dependencies}")
    bfvm = max(libraries, key=lambda path: path.stat().st_mtime_ns)
    search = [item for path in sorted({lib.parent for lib in dependencies.rglob("*.rlib")})
              for item in ("-L", f"dependency={path}")]
    archived = subprocess.check_output(
        ["git", "archive", "--format=zip", BASE, "bfsdl"], cwd=ROOT
    )
    with tempfile.TemporaryDirectory(prefix="aw-oracle-") as temporary:
        folder = Path(temporary)
        reference = folder / "reference"
        with zipfile.ZipFile(io.BytesIO(archived)) as source:
            source.extractall(reference)
        traces = []
        for label, source_root in [("reference", reference), ("candidate", ROOT)]:
            build = folder / label
            build.mkdir(exist_ok=True)
            lib = build / "libbfsdl.rlib"
            exe = build / "probe.exe"
            subprocess.run(RUST + ["--crate-type", "rlib", "--crate-name", "bfsdl",
                            str(source_root / "bfsdl/src/lib.rs"),
                            "--extern", f"bfvm={bfvm}", *search, "-o", str(lib)], check=True)
            cfg = ["--cfg", "configurable"] if label == "candidate" else []
            subprocess.run(RUST + [str(ROOT / "tools/configuration_first_probe.rs"),
                            *cfg, "--extern", f"bfsdl={lib}", *search, "-o", str(exe)], check=True)
            args = [str(ROOT / "config/movement.default.toml")] if cfg else []
            traces.append(subprocess.check_output([str(exe), *args]))
    evidence = ROOT / "native-ascension-evidence"
    for name, trace in zip(("precision-oracle", "configuration-first"), traces):
        (evidence / f"{name}-trace.txt").write_bytes(trace)
    assert traces[0] == traces[1], "Windows differential diverged from Precision Update"
    rows = traces[1].splitlines()
    lab = [row for row in rows if row.startswith(b"lab ")]
    assert len(rows) == 3077 and len(lab) == 2580
    assert lab[:860] == lab[860:1720] == lab[1720:]
    digest = hashlib.sha256(traces[1]).hexdigest()
    result = f"Exact match to {BASE}, {len(rows)} lines, 30/60/120 FPS, SHA-256 {digest}"
    (evidence / "configuration-equivalence.txt").write_text(result + "\n", encoding="utf-8")
    print(result)


if __name__ == "__main__":
    run()
