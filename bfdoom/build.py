"""Validate and assemble reproducible Brainfuck programs."""

import argparse
from pathlib import Path

from .classic import Game, MAP, MAPS
from .engine import HEIGHT, SLOPES, tile


def generate(map_name="campaign", *, levels=None, fov=60, profile="legacy", world_size="medium"):
    if map_name == "beyond-256":
        from .beyond import generate_beyond

        return generate_beyond(world_size, levels=levels, fov=fov, profile=profile)
    if map_name == "combat-momentum":
        from .combat import COMBAT_LEVELS, generate_combat

        return generate_combat(COMBAT_LEVELS if levels is None else levels, fov, profile)
    if map_name == "expansion":
        from .expansion import LEVELS, generate_expansion

        return generate_expansion(LEVELS if levels is None else levels, fov, profile)
    if map_name in ("campaign", "cardinal", "angular-optimized", "realtime", "glyph", "immersion"):
        from .campaign import generate_campaign
        from .config import validate_levels
        from .levels import LEVELS

        checked = validate_levels(LEVELS if levels is None else levels)
        if map_name == "glyph":
            from .glyph import generate_glyph

            return generate_glyph(checked, fov, profile)
        if map_name == "immersion":
            from .immersion import generate_immersion

            return generate_immersion(checked, fov, profile)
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
    from .glyph import PROFILES

    directory = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description="Generate a Brainfuck program.")
    source = parser.add_mutually_exclusive_group()
    source.add_argument("--map", choices=("campaign", "cardinal", "angular-optimized", "angular-demo", "engine-demo", "realtime", "glyph", "immersion", "expansion", "combat-momentum", "beyond-256", "visual-evolution", "perspective-scale", "native-evolution", "kinetic-evolution", *MAPS))
    source.add_argument("--config", type=Path, help="assemble a campaign from a JSON file")
    parser.add_argument("--fov", type=int, help="horizontal degrees for the angular renderer")
    profiled = ("glyph", "immersion", "expansion", "combat-momentum", "beyond-256")
    parser.add_argument("--profile", choices=PROFILES, help="resolution profile for angular presentation variants")
    parser.add_argument("--world-size", choices=("small", "medium", "large"), help="Beyond 256 technical map")
    parser.add_argument("--visual-mode", choices=("classic", "hybrid"))
    parser.add_argument("--scenario", choices=("sandbox", "benchmark", "campaign", "boss", "lab", "game-feel", "kinetic-lab"))
    parser.add_argument("--output", type=Path, help="destination for the generated Brainfuck")
    parser.add_argument("--spatial-preview", action="store_true", help="enable hosted firearm geometry in Kinetic")
    parser.add_argument("--jump-ms", type=int, choices=(450, 550, 650), help="experimental jump airtime")
    parser.add_argument("--ceiling-subunits", type=int, action="append",
                        help="ceiling height per level, in units of 1/256 tile; repeat in level order")
    parser.add_argument("--gunplay-balance", action="store_true",
                        help="experimental exact rifle damage in Kinetic Lab")
    args = parser.parse_args()
    if args.gunplay_balance and (
        args.map != "kinetic-evolution" or args.scenario != "kinetic-lab" or not args.jump_ms
    ):
        parser.error("--gunplay-balance requires kinetic-evolution, kinetic-lab and --jump-ms")
    if args.ceiling_subunits and not args.jump_ms:
        parser.error("--ceiling-subunits requires --jump-ms")
    if args.jump_ms and not args.spatial_preview:
        parser.error("--jump-ms requires --spatial-preview")
    if args.scenario == "kinetic-lab" and not args.spatial_preview:
        parser.error("kinetic-lab requires --spatial-preview")
    if args.spatial_preview and args.map != "kinetic-evolution":
        parser.error("--spatial-preview requires --map kinetic-evolution")
    if args.profile and args.map not in profiled:
        parser.error("--profile requires a renderer with configurable dimensions")
    if args.world_size and args.map != "beyond-256":
        parser.error("--world-size requires --map beyond-256")
    if (args.visual_mode or args.scenario) and args.map not in ("visual-evolution", "perspective-scale", "native-evolution", "kinetic-evolution"):
        parser.error("--visual-mode and --scenario require a visual renderer")
    if args.scenario == "lab" and args.map not in ("perspective-scale", "native-evolution", "kinetic-evolution"):
        parser.error("lab requires Perspective & Scale, Native Evolution or Kinetic Evolution")
    if args.scenario == "game-feel" and args.map not in ("native-evolution", "kinetic-evolution"):
        parser.error("game-feel requires Native Evolution or Kinetic Evolution")
    if args.map in ("native-evolution", "kinetic-evolution") and (args.fov is not None or args.visual_mode):
        parser.error("Native FOV and mode are selected by the frontend")
    profile = args.profile or ("medium" if args.map in profiled[1:] else "legacy")
    try:
        levels = None
        if args.config is not None:
            from .config import read_config

            levels = read_config(args.config)
        if args.map in ("native-evolution", "kinetic-evolution"):
            from .native import generate_native

            scenario = args.scenario or "lab"
            artifact = generate_native(scenario, kinetic=args.map == "kinetic-evolution",
                                       spatial_preview=args.spatial_preview, jump_ms=args.jump_ms,
                                       ceilings=args.ceiling_subunits, gunplay_balance=args.gunplay_balance)
        elif args.map == "perspective-scale":
            from .perspective import DEFAULT_FOV, generate_perspective

            mode = args.visual_mode or "hybrid"
            scenario = args.scenario or "sandbox"
            fov = DEFAULT_FOV if args.fov is None else args.fov
            artifact = generate_perspective(mode, scenario, fov)
            print(f"Perspective & Scale {mode}/{scenario}, 33 rays, "
                  f"FOV {fov if mode == 'hybrid' else 60} degrees")
        elif args.map == "visual-evolution":
            from .visual import generate_visual
            mode = args.visual_mode or "hybrid"
            scenario = args.scenario or "sandbox"
            artifact = generate_visual(mode, scenario)
        else:
            artifact = generate(args.map or "campaign", levels=levels, fov=60 if args.fov is None else args.fov,
                                profile=profile, world_size=args.world_size or "medium")
    except (ValueError, OSError) as error:
        parser.error(str(error))
    output = args.output
    if output is None:
        if args.map in ("native-evolution", "kinetic-evolution"):
            suffix = "-spatial-preview" if args.spatial_preview else ""
            if args.jump_ms:
                suffix += f"-jump{args.jump_ms}"
            if args.ceiling_subunits:
                suffix += "-ceiling" + "-".join(map(str, args.ceiling_subunits))
            output = directory / "build" / f"{args.map}-{scenario}{suffix}.bf"
            output.parent.mkdir(exist_ok=True)
        elif args.map == "perspective-scale":
            label = "lab" if scenario == "lab" and mode == "hybrid" else mode
            if scenario != "sandbox" and label != "lab":
                label += f"-{scenario}"
            if fov != DEFAULT_FOV and mode == "hybrid":
                label += f"-fov{fov}"
            output = directory / "build" / f"perspective-scale-{label}.bf"
            output.parent.mkdir(exist_ok=True)
        elif args.map == "visual-evolution":
            suffix = "" if scenario == "sandbox" else f"-{scenario}"
            output = directory / "build" / f"visual-evolution-{mode}{suffix}.bf"
            output.parent.mkdir(exist_ok=True)
        elif args.map in profiled:
            variant = profile
            if args.map == "beyond-256":
                variant = args.world_size or "medium"
                if profile != "medium":
                    variant += f"-{profile}"
            output = directory / "build" / f"{args.map}-{variant}.bf"
            output.parent.mkdir(exist_ok=True)
        else:
            output = directory / "doom.bf"
    output.write_bytes(artifact)


if __name__ == "__main__":
    main()
