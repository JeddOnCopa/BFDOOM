# BFDOOM

[![Preview v0.10.1](https://img.shields.io/badge/preview-v0.10.1-blue)](CHANGELOG.md)
[![MIT License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Python 3.10+](https://img.shields.io/badge/python-3.10%2B-blue)](#play)

**Eight instructions. Zero remorse.**

- **Engine** BFEngine
- **Game in development** Chronicles of a Software War Criminal
- **Studio** Eight Instructions Studios

BFDOOM is an independent first-person ASCII game inspired by DOOM (1993). It is not affiliated with id Software. The playable [doom.bf](doom.bf) program contains only the eight Brainfuck instructions. Movement, collisions, integer raycasting, enemy turns, combat, the HUD, and the win and loss conditions all run on the Brainfuck tape.

## SDL3 real-time play

The [Native Evolution preview](docs/bfengine-v0.10.3-native-evolution.md) runs a Brainfuck gameplay core with Rust raycasting and pixel composition. Use `--native` with a BFN artifact. Classic and Hybrid Legacy remain available.

The [Perspective & Scale preview](docs/bfengine-v0.10.2-perspective-scale.md) adds rectilinear FOV profiles, perpendicular-depth scaling and near clipping. Generate it with `python -m bfdoom.build --map perspective-scale --fov 90`. It uses the existing BFG v1 decoder.

The [Visual Evolution preview](docs/bfengine-v0.10.1-visual-evolution.md) adds a hybrid pixel renderer and vertical aim. Brainfuck owns simulation, raycasting, projection, visibility and hit testing. The new SDL3 frontend decodes the projected frame and composes its pixel materials. Classic ASCII remains available. The preview requires a frontend rebuilt from this revision.

The [Beyond 256 preview](docs/bfengine-v0.10.0-beyond-256.md) adds technical maps with segmented coordinates. Generate the 32 × 32 Extended Arena with `python -m bfdoom.build --map beyond-256 --world-size medium`. Run `bfsdl.exe --combat-input build/beyond-256-medium.bf` with the Combat & Momentum frontend. The raycasting view is 33 × 21.

The [Combat & Momentum candidate](docs/bfengine-v0.9.1-combat-momentum.md) adds ammunition caches, melee, frontal guard, jump and crouch. Generate it with `python -m bfdoom.build --map combat-momentum`. Use a rebuilt SDL launcher with `--combat-input` for the new controls.

The [Expansion preview](docs/bfengine-v0.9-expansion.md) adds a 16 × 16 campaign candidate with four enemies per level. Generate `build/expansion-medium.bf` with `python -m bfdoom.build --map expansion` and pass that file to BFSDL.

The [Immersion renderer](docs/bfengine-v0.8-immersion.md) adds first-person character weapons, tick-based reactions and lighting. Run `python -m bfdoom.build --map immersion` to generate `build/immersion-medium.bf` for BFSDL. Glyph Geometry and the original real-time artifact remain available.

The experimental [Glyph Geometry renderer](docs/bfengine-v0.7-glyph-geometry.md) builds shapes from individual characters. Generate it with `python -m bfdoom.build --map glyph --profile medium --output glyph-medium.bf` and pass `glyph-medium.bf` to BFSDL. The original campaign artifact remains the default documented below.

**BFEngine v0.6.1 — First Contact**

```console
cargo run --manifest-path bfsdl/Cargo.toml --release --locked -- realtime.bf
```

BFSDL draws the ASCII characters and colors emitted by Brainfuck in a resizable window. Aim with SDL relative mouse input or **Q/E**. Use **W/A/S/D**, left click or **F**, **R**, and **1/2** to move, fire, reload and select weapons. **Esc** releases the mouse and pauses. **F11** toggles fullscreen and **X** exits. Use `--no-mouse` for keyboard-only play. See the [SDL3 build and validation report](docs/bfengine-v0.6-sdl.md) for prerequisites, dependencies and platform validation.

The [v0.6.1 release validation report](docs/bfengine-v0.6.1-first-contact.md) tracks build and package availability. The [run guide](docs/bfsdl-release-run.md) covers archive verification and the desktop acceptance checks.

## Terminal real-time play

**BFEngine v0.5.1 — Human Interface**

```console
python -m bfdoom.build --map realtime --output realtime.bf
cargo run --manifest-path bfvm/Cargo.toml --release --locked -- --live --metrics realtime.bf
```

Hold **W/A/S/D** to move and **Q/E** to turn. Use **F** or the left mouse button to fire, **R** to reload, **1/2** to equip, **O** to interact and **Esc** to pause or resume. Exit with **X** or **Ctrl+C**. On focus loss the adapter releases held inputs and pauses the game. Refocus and press **Esc** to resume.

The default display is monochrome. Add `--color` after `--live` for colored game output, `--sensitivity 2` for higher mouse sensitivity or `--no-mouse` for keyboard-only play. Mouse aim is experimental and uses horizontal changes in terminal columns. Start with a terminal around 120 columns by 50 rows.

Native mode needs Windows console input records or a Linux terminal that reports CSI-u key releases. Use `--live --line-input` for the portable line-command adapter. That mode accepts `hold wd`, `hold`, `act f`, `pause` and `quit` with Enter. See the [compatibility and validation report](docs/bfengine-v0.5.1-human-interface.md) for the evidence by platform and the remaining physical-device checks.

For the Windows MSVC build commands, the Linux PTY check and the relative-mouse evaluation, see [v0.5.2 — Breaking the Chains](docs/bfengine-v0.5.2-breaking-the-chains.md).

## Play

Use Python 3.10 or later. BFDOOM uses the standard library and requires no package installation. Start the game from the repository root.

```console
python -m bfdoom
```

On Windows, you can also use `py -m bfdoom` in PowerShell or the VS Code integrated terminal. The game accepts one lowercase key per turn without Enter in an interactive terminal.

| Key | Action |
| --- | --- |
| `w` / `s` | Move forward / backward |
| `a` / `d` | Strafe left / right |
| `q` / `e` | Turn left / right by 11.25 degrees |
| `[` / `]` | Turn left / right by one angle unit (1.40625 degrees) |
| `z` / `c` | Move diagonally forward-left / forward-right |
| `f` | Fire along the center ray |
| `r` | Reload the equipped weapon |
| `1` / `2` | Equip pistol / shotgun |
| `o` | Open the door directly ahead if you have the level key |
| `v` | Toggle ANSI color without advancing the turn |
| `.` | Wait one turn |
| `x` | Quit |

The default game is a three-level campaign with 256 headings, subcell movement, and angular raycasting. Clear every enemy and reach each exit `X` to advance. Health, weapons, and ammunition carry over. Keys belong to a single level. The last arena holds **Z ? THE COMPILER**.

| Weapon | Magazine | Damage | Ammunition |
| --- | ---: | ---: | --- |
| Pistol | 6 | 1 | Bullets, 12 in reserve at startup |
| Shotgun | 2 | 3 | Shells, with two loaded when collected |

A valid reload or weapon switch gives enemies a turn. Pickups are `A` bullets, `C` shells, `G` shotgun, `H` medkit, and `K` key. A closed door `D` blocks movement and fire. The display starts in monochrome and includes a tactical minimap, aiming reticle, equipped weapon, and recent event log. Walk onto pickups to collect them. `H` is a medkit tile. The minimap shows only discovered objects and enemies. A lowercase enemy is its last known position. Attacks report direction, enemy type, and actual damage in both display modes.

## Build, test, and benchmark

```console
python -m bfdoom.build
python -m unittest discover -v
python benchmark.py --workload victory --rounds 7 --warmup 1
```

The build regenerates the campaign artifact byte for byte. The complete suite includes four conventional-VM runs and can take several minutes. The v0.3.0 campaign remains available with `--map cardinal`. The v0.2.0 single-map programs remain available with `--map base` and `--map crossing`. For example, build and launch the alternate layout as follows.

```console
python -m bfdoom.build --map crossing --output crossing.bf
python -m bfdoom crossing.bf
```

For a matched campaign and v0.2.0 startup benchmark, run the commands below. The benchmark reports the Python and OS versions, artifact and output hashes, and compile and frame timings. Terminal repaint and human input time are excluded.

```console
python benchmark.py --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --classic --workload first --rounds 3 --warmup 1 --profile
```

## Reuse BFEngine

The angular navigation demo uses the same motion, collisions, grid, and angular DDA as the campaign. It shows the angle and fractional position. Reach `X` by going around the blocked direct route.

```console
python -m bfdoom.build --map angular-demo --output demo.bf
python -m bfdoom demo.bf
```

From the demo spawn, `aawwwwwd` reaches the exit. Set the horizontal field of view at build time with `--fov` (20 to 110 degrees, default 60). To assemble a configurable campaign, pass `--config levels.json --output custom.bf`. The [engine separation guide](docs/engine-separation.md) documents the schema, event ordering, damage directions, and discovery rules.

## BFVM native runtime

BFVM is a dependency-free Rust crate that compiles generic Brainfuck to an intermediate instruction stream. The same `doom.bf` runs in BFVM, the Python reference VM, and compatible independent interpreters.

```console
cargo run --manifest-path bfvm/Cargo.toml --release --locked -- doom.bf
```

The native terminal adapter redraws on form feed and reads bytes through the terminal's normal input mode. Use `--raw` for binary streams and `--state PATH` to record the final pointer and tape. On Windows, follow your existing application control policies when executing unsigned local builds. See the [runtime and benchmark guide](docs/bfvm.md), the [native validation report](docs/bfvm-native-validation.md) and the [Windows investigation](docs/bfvm-windows-security.md).

The experimental `--map angular-optimized` build reduces arithmetic in the angular DDA. The default build remains byte-for-byte identical to the audited artifact so runtime comparisons use the same source.

## Brainfuck interpreters

Use a zero-initialized tape of the size listed in the [interpreter contract](docs/compatibility.md), wrapping 8-bit cells, and byte I/O. Start the pointer at cell zero. Send lowercase command bytes and use `x` to quit across differing EOF conventions. The included runner writes zero on EOF and, in interactive mode, treats form feed (byte 12) as a screen redraw. Use `--raw` for byte-for-byte output. See [Interpreter compatibility](docs/compatibility.md) for the full contract.

## Project scope

The campaign uses three 8 × 8 maps, subcell movement, 256 headings, and a 17 × 11 view. The Python runtime provides a generic Brainfuck VM and terminal I/O. The generator and the test-only geometric oracle run separately from gameplay.

- [Campaign verification and reproducible routes](docs/campaign-report.md)
- [The 360° Incident: design, tests, and performance](docs/angular-engine.md)
- [BFEngine separation and validation](docs/engine-separation.md)
- [Previous technical architecture (Spanish)](docs/arquitectura.md)
- [v0.1.0 release validation report](docs/test-report.md)
- [Changelog](CHANGELOG.md)
- [BFDOOM v0.1.0 — Crimes Against Software Engineering Edition](docs/release-notes-v0.1.0.md)
- [GitHub Actions workflow](.github/workflows/ci.yml)

## License

BFDOOM is available under the [MIT License](LICENSE). Copyright (c) 2026 Eduardo Juarez. The project contains no original DOOM source code, graphics, music, or other proprietary game assets.
