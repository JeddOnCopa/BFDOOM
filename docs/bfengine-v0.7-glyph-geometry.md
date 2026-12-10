# BFEngine v0.7.0 — Glyph Geometry

Objects are built from characters. The optional Glyph Geometry campaign keeps the original Brainfuck input and frame protocol, so the same BFVM and SDL frontend can present it.

## A · Baseline and audit

The original accepted revision is `40ff318`, preserved by `restore/bfengine-v0.6.1-first-contact`. Development is local on `feature/glyph-geometry`. Both original artifacts still regenerate byte for byte. The known Linux BFVM terminal CSI-u PTY failure remains open and is separate from the SDL builds.

The Product Owner reported a physical Windows x64 v0.6.1 run at 17 × 11 with 93 frames in 3.076 s, 30.23 FPS, 184 ticks and zero discarded pulses. VM retained storage was 28,096,832 bytes. Brainfuck render median/P95/max was 5.524/6.9873/7.3412 ms, SDL presentation median/P95 was 1.6614/2.5683 ms, and simulation batch median was 0.0252 ms. The single input-to-present sample was 30.6181 ms. Those numbers describe a short historical physical session.

The prior renderer traced a DDA ray per column. Terrain and occupants could stop the same ray, one depth band selected a solid strip, and a pickup could replace one character. Major costs include ray traversal, projection, and moving bytes between scratch, indexed buffers and output.

## B · Build-time profiles

| CLI profile | Raycast grid | Use |
| --- | --- | --- |
| `legacy` | 17 × 11 | Default for Glyph Geometry |
| `low` | 25 × 15 | Intermediate |
| `medium` | 33 × 21 | Experimental |

```powershell
New-Item -ItemType Directory -Force build | Out-Null
python -m bfdoom.build --map glyph --profile medium --output build/glyph-medium.bf
& 'C:\path\to\bfsdl.exe' build/glyph-medium.bf
```

Use a separate output path. The established `doom.bf` and `realtime.bf` remain the reference builds. The generated variants only use the eight original instructions. No SDL code or dependencies changed.

Omitting `--output` for `--map glyph` writes to `build/glyph-<profile>.bf`. For the terminal frontend, pass the same file to `cargo run --manifest-path bfvm/Cargo.toml --release --locked -- --live build/glyph-medium.bf`.

## C · Surfaces and masks

- Brainfuck traces the first solid wall, closed door or exit and the nearest intervening entity or pickup on each ray. A solid tile stops further visibility. The renderer draws the opaque background first and then fills the solid cells of the foreground mask. The original aim path still resolves combat.
- Walls are built from `W`, with ANSI intensity changes to distinguish near courses. `D` defines the door frame and panel. Insets are opaque dark areas, so the door remains a visual barrier. The floor uses dots and the ceiling uses spaces. The centered reticle remains `+`.
- The viewport uses `S` for sentries, `L` for stalkers, `T` for tanks, and `C` for The Compiler. Pickups use `A`, `G`, `K` and `H`. The minimap continues using the original campaign identifiers. Each template contains solid and transparent positions and uses a single glyph when painted. The boss uses a wider upper silhouette and a distinct color.
- Screen-space runs of rays that hit the same tile supply the horizontal mask coordinate. The perpendicular depth band controls projected height and shading. This is a tile-face approximation. An object clipped by the screen or an obstruction can show a resampled silhouette. At most one transparent layer is retained per ray. The visible geometry renders through its holes. Farther sprites on that same ray are outside this first implementation.
- Bytecode for column composition and row emission is shared. Emitting color logic separately at each pixel produced roughly 325 MB for medium before the row loop change. A 33 × 21 screen has 3.7 times as many cells as 17 × 11. The actual render cost also depends on ray length, object runs, memory traffic and color transitions. A depth buffer for multiple transparent layers or full billboard projection would need a separate measured revision. Profiles at 40 × 25 and higher remain deferred.

## D · Controls and acceptance

| SDL control | Action |
| --- | --- |
| W / S, A / D | Move forward/backward and strafe left/right |
| Mouse, Q / E | Rotate horizontally |
| Left click or F | Fire |
| R | Reload |
| 1 / 2 | Equip pistol / shotgun |
| O | Open a door with its key |
| Esc | Pause, release mouse capture, or resume |
| F11 | Toggle fullscreen |
| X or close window | Exit |

The HUD preserves the equipped weapon, magazine, reserve, cardinal heading and numeric angle. The weapon illustration is built from `P` or `G`. No level layout, weapon, enemy, damage or ammunition rule changes.

## E · Reproduction

```powershell
python -m unittest discover -q
python tools/benchmark_glyph.py 'C:\path\to\bfsdl.exe' --seconds 5 --report docs/bfengine-v0.7-glyph-benchmark.json
```

The benchmark pins a single SDL executable and reports the executable and source hashes. It presents the startup scene with color enabled on SDL dummy/software, with no physical input. On a physical renderer, use the release guide's controls, repeat the visibility and door checks while moving, and capture a sustained 60-second session with mouse input. Compare dropped pulses and frame percentiles before promoting medium.

### Regression evidence

| Acceptance item | Evidence |
| --- | --- |
| Original artifacts | Both regenerate byte for byte with the v0.6.1 hashes. |
| Brainfuck semantics | The mask lab produced the same output, full tape and final pointer under both Python VMs. Generated glyph source contains only the original eight instructions. |
| Geometry and perspective | The glyph suite tests medium dimensions, center reticle, fixed FOV, distance scaling and distinct sentry and Compiler silhouettes. |
| Transparency and occlusion | The tests check transparent holes on visible objects and no enemy behind a wall or closed door. |
| Campaign and controls | The 62 baseline tests and all five glyph tests passed. The complete victory and defeat replays ended with the same output as the original campaign. The gameplay emitters and host input protocol remain in place. |
| SDL | The existing Windows release executable ran all four timed comparisons with SDL dummy/software. |
| Physical play | Visual recognition during motion, physical mouse latency and sustained 60-second measurements remain pending for v0.7.0. |

### Matched Windows SDL dummy benchmark

All four runs lasted five seconds on the same host and executable. The archived raw data records hashes, exact times, tick statistics, and retained VM bytes. [Benchmark JSON](bfengine-v0.7-glyph-benchmark.json)

| Profile | Source bytes | VM retained bytes | Brainfuck render median / P95 / max | SDL presentation P95 | FPS | Dropped pulses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| v0.6.1 baseline | 5,630,604 | 28,096,832 | 6.196 / 8.014 / 10.971 ms | 1.869 ms | 30.00 | 0 |
| Glyph 17 × 11 | 9,672,656 | 36,724,448 | 8.666 / 11.023 / 15.292 ms | 1.914 ms | 29.99 | 0 |
| Glyph 25 × 15 | 15,181,377 | 55,703,280 | 10.598 / 16.304 / 18.992 ms | 2.201 ms | 29.99 | 0 |
| Glyph 33 × 21 | 24,540,362 | 72,548,480 | 13.665 / 23.255 / 31.008 ms | 2.916 ms | 29.99 | 0 |

The generated tape layouts reserve 2,816, 4,812 and 7,998 cells, respectively, within the same 30,000-cell runtime tape. The retained figure also includes the compiled VM program. Medium's measured render P95 is about 2.9 times the matched baseline and retained VM storage is about 2.6 times the baseline. Keep medium experimental until a sustained physical test under movement and combat confirms the remaining frame budget.
