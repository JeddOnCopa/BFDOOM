"""Export the existing Kinetic Lab as a versioned Rust-side resource."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bfdoom.native import KINETIC_LAB

rows, (x, y), actors = KINETIC_LAB
lines = ["AWMAP 1", f"{len(rows[0])} {len(rows)} {x} {y}", *rows]
lines.extend(f"{kind} {x} {y}" for kind, x, y in actors)
Path(sys.argv[1]).write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")
