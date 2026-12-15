"""Export existing Gunplay Lab or Nightfall maps as versioned Rust resources."""
import argparse
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from bfdoom.native import KINETIC_LAB
from bfdoom.visual import SCENARIOS


def export(level, destination):
    rows, (x, y), actors = level
    lines = ["AWMAP 1", f"{len(rows[0])} {len(rows)} {x} {y}", *rows]
    lines.extend(f"{kind} {x} {y}" for kind, x, y in actors)
    destination.write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--nightfall", action="store_true", help="export all existing Nightfall levels into a directory")
    args = parser.parse_args()
    if args.nightfall:
        args.destination.mkdir(parents=True, exist_ok=True)
        for number, level in enumerate(SCENARIOS["campaign"], 1):
            export(level, args.destination / f"nightfall-{number}.awmap")
    else:
        export(KINETIC_LAB, args.destination)


if __name__ == "__main__":
    main()
