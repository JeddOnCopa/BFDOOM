"""Validate and assemble reproducible Brainfuck programs."""

import argparse
from pathlib import Path

from .classic import Game, MAP, MAPS
from .engine import HEIGHT, SLOPES, tile


def generate(map_name="campaign", *, levels=None, fov=60):
    if map_name in ("campaign", "cardinal", "angular-optimized", "realtime"):
        from .campaign import generate_campaign
        from .config import validate_levels
        from .levels import LEVELS

        checked = validate_levels(LEVELS if levels is None else levels)
        if map_name == "realtime":
            from .realtime import generate_realtime

            return generate_realtime(checked, fov)
        if map_name == "cardinal":
            return generate_campaign(checked)
        from .angular_game import generate_angular

        return generate_angular(checked, fov, compact_residue=map_name == "angular-optimized")
    if map_name == "angular-demo":
        from .angular_demo import generate_angular_demo

        return generate_angular_demo(fov)
    if map_name == "engine-demo":
        from .demo import generate_demo

        return generate_demo()
    game = Game(MAPS[map_name])
    game.turn_loop()
    return game.bf.source()


def main():
    directory = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description="Generate a Brainfuck program.")
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--map", choices=("campaign", "cardinal", "angular-optimized", "angular-demo", "engine-demo", "realtime", *MAPS))
    source.add_argument("--config", type=Path, help="assemble a campaign from a JSON file")
    parser.add_argument("--fov", type=int, default=60, help="horizontal degrees for the angular renderer")
    parser.add_argument("--output", type=Path, default=directory / "doom.bf")
    args = parser.parse_args()
    try:
        levels = None
        if args.config is not None:
            from .config import read_config

            levels = read_config(args.config)
        artifact = generate(args.map or "campaign", levels=levels, fov=args.fov)
    except (ValueError, OSError) as error:
        parser.error(str(error))
    args.output.write_bytes(artifact)


if __name__ == "__main__":
    main()
