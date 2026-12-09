# BFDOOM

[![Release v0.1.0](https://img.shields.io/badge/release-v0.1.0-blue)](docs/release-notes-v0.1.0.md)
[![MIT License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Python 3.10+](https://img.shields.io/badge/python-3.10%2B-blue)](#play)

**Because running DOOM in C was too reasonable.**

BFDOOM is an independent first-person ASCII game inspired by DOOM (1993). It is not affiliated with id Software. The playable [doom.bf](doom.bf) program contains only the eight Brainfuck instructions. Movement, collisions, integer raycasting, enemy turns, combat, the HUD, and the win and loss conditions all run on the Brainfuck tape.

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
| `q` / `e` | Turn left / right by 90 degrees |
| `f` | Fire along the center ray |
| `.` | Wait one turn |
| `x` | Quit |

You start with five health and eight rounds. Each sentry takes two hits. Clear both sentries and reach the exit marked `X`. The HUD shows health, ammunition, sentries remaining, and heading.

## Build, test, and benchmark

```console
python -m bfdoom.build
python -m unittest discover -v
python benchmark.py --workload victory --rounds 7 --warmup 1
```

The build regenerates the checked-in artifact byte for byte. The test suite runs two complete games in the conventional interpreter and can take over a minute. The following commands build and launch the alternate layout.

```console
python -m bfdoom.build --map crossing --output crossing.bf
python -m bfdoom crossing.bf
```

For a matched startup benchmark, run the command below twice, adding `--plain` to the second run. The benchmark reports the Python and OS versions, artifact and output hashes, and compile and frame timings. Terminal repaint and human input time are excluded.

```console
python benchmark.py --workload first --rounds 3 --warmup 0
```

## Brainfuck interpreters

Use a zero-initialized tape of at least 486 cells, wrapping 8-bit cells, and byte I/O. Start the pointer at cell zero. Send lowercase command bytes and use `x` to quit across differing EOF conventions. The included runner writes zero on EOF and, in interactive mode, treats form feed (byte 12) as a screen redraw. Use `--raw` for byte-for-byte output. See [Interpreter compatibility](docs/compatibility.md) for the full contract.

## Project scope

v0.1.0 has two 8 × 8 maps, grid movement, four headings, and a 17 × 11 view. The Python runtime provides a generic Brainfuck VM and terminal I/O. The generator and the test-only geometric oracle run separately from gameplay.

- [Technical architecture (Spanish)](docs/arquitectura.md)
- [Release validation report](docs/test-report.md)
- [Changelog](CHANGELOG.md)
- [BFDOOM v0.1.0 — Crimes Against Software Engineering Edition](docs/release-notes-v0.1.0.md)
- [GitHub Actions workflow](.github/workflows/ci.yml)

## License

BFDOOM is available under the [MIT License](LICENSE). Copyright (c) 2026 Eduardo Juarez. The project contains no original DOOM source code, graphics, music, or other proprietary game assets.
