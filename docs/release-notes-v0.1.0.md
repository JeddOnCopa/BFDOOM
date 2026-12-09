# BFDOOM v0.1.0 — Crimes Against Software Engineering Edition

**Because running DOOM in C was too reasonable.**

BFDOOM is an independent project inspired by DOOM (1993). It is not affiliated with id Software. Its maps, ASCII output, and game implementation are original to BFDOOM.

## Play

From the repository directory, run `python -m bfdoom` with Python 3.10 or later. The Windows launcher also supports `py -m bfdoom`. The game uses the Python standard library.

This release includes two 8 × 8 maps, a 17 × 11 first-person view, and turn-based movement and combat. Eliminate both sentries and reach the exit. Movement, raycasting, collisions, enemy turns, combat, health, ammunition, and win and loss conditions execute in Brainfuck.

## Verification

- `doom.bf` contains 1,890,854 bytes, all legal Brainfuck instructions.
- SHA-256 `0a958ca68bc1ebaca21cb9d23d2bf3fd62cde5ccff1549b3cb9f9a2cefa1feb5`.
- Regenerate the artifact with `python -m bfdoom.build` and run the suite with `python -m unittest discover -v`.
- The suite covers both maps, corner ties and occlusion, ANSI redraws, and complete win and loss transcripts in both VM modes.
- The GitHub Actions workflow runs the suite on Windows and Linux with Python 3.10 and 3.14.

Grid movement and four cardinal headings define the scope of this release. See the [test report](test-report.md) and [Brainfuck interpreter requirements](compatibility.md) for validation details, performance results, and byte I/O conventions.

Released under the [MIT License](../LICENSE). Copyright (c) 2026 Eduardo Juarez.
