# BFEngine v0.8.0 — Immersion

Eight Instructions Studios · BFDOOM

## A · Baseline

The Product Owner and QA accepted Glyph Geometry's physical usability on Windows. Sustained physical performance remains open. The earlier SDL dummy P95 figures were 11.02, 16.30 and 23.26 ms for 17 × 11, 25 × 15 and 33 × 21. The original Git restoration point remains `restore/bfengine-v0.7.0-glyph-preview` at `a3cc2b4`. Immersion work is on the local `feature/immersion` branch.

## B · Presentation

SDL now fits the complete Brainfuck frame to the output dimensions. A single uniform fractional scale replaces the fixed 96-column, 36-row minimum and integer rounding. The window centers the result, and unused space remains where the aspect ratios differ. The active scene uses the real output size for each presentation. The ending redraws when exposed or resized. Fullscreen and window resizing use the same fit.

The pure Rust fit and its test compiled locally. Windows Application Control blocked the newly built test executable at launch. The comparison benchmarks used the previously validated v0.6.1 executable and therefore measure the new Brainfuck frame workload with the original SDL fit. The rebuilt fit still needs an authorized SDL run. [Windows environment history](bfvm-windows-security.md)

## C–E · Frame composition

Brainfuck stamps `P` and `G` silhouettes into the bottom of the raycast grid after the depth and sprite pass. The equipped weapon selects the shape. Successful shots set a seven-tick timer, which drives a brief same-glyph flash, recoil and nearby wall brightening. Empty magazines produce the existing message and leave the flash clock alone. The existing reload and switch timers select lowered or transitioning poses. Movement bob advances on actual subcell movement. Pause freezes animation timers along with simulation.

Each enemy slot stores a cosmetic phase and lifetime. Movement, successful attacks, hits and deaths use masks with the original glyph. The corpse effect expires after 24 ticks and has no collision or combat role. The minimap and aim label only mark living enemies. A successful door interaction leaves a short receding `D` mask while the already-open door has its original collision behavior. The current campaign has no close-door action.

Wall illumination uses perpendicular distance bands and the DDA crossing axis. Damage tints the outer view columns and leaves their characters intact. The HUD keeps health, level, heading, equipped weapon, magazine, reserve, keys, reload state, minimap, directional damage and boss health. Shorter help lines reduce the logical canvas width.

No new dependencies, assets or VM operations are required. The first-person layer, shading and all temporal choices are Brainfuck output. Rust scales and draws that output.

## F · Verification and benchmarks

```powershell
python -m unittest discover -q
python tools/benchmark_glyph.py 'C:\path\to\bfsdl.exe' --immersion --seconds 5 --report docs/bfengine-v0.8-benchmark.json
python tools/benchmark_immersion_replays.py --report docs/bfengine-v0.8-replay-benchmark.json
```

The live comparison pins one Windows executable and uses SDL dummy/software for an idle color scene. Scripted input uses the optimized Python reference to separate simulation and Brainfuck frame time. Its three-frame samples cover static, movement, rotation, combat, fire/reload, overlapping actions, a two-enemy room and the original Compiler encounter. The scripted results describe VM work without SDL or a wall-clock scheduler. Effective FPS and dropped pulses come from the SDL comparison.

| Windows dummy workload | FPS | Render median / P95 / max | SDL P95 | Dropped | VM retained bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| v0.6.1 17 × 11 | 30.00 | 4.736 / 8.264 / 10.530 ms | 1.751 ms | 0 | 28,096,832 |
| Glyph 33 × 21 | 30.00 | 11.171 / 19.399 / 21.482 ms | 1.575 ms | 0 | 72,548,480 |
| Immersion 17 × 11 | 29.99 | 8.290 / 10.189 / 12.664 ms | 1.388 ms | 0 | 55,757,760 |
| Immersion 25 × 15 | 30.00 | 8.836 / 14.842 / 15.774 ms | 1.229 ms | 0 | 72,654,992 |
| Immersion 33 × 21 | 30.00 | 10.550 / 19.293 / 21.015 ms | 1.339 ms | 0 | 72,741,024 |

The initial medium run reached 26.41 FPS and discarded two pulses. The emitter now skips corpse lookup on frames without a live corpse effect. The final five-second medium run reached 30 FPS with zero discarded pulses and retained roughly the matched Glyph medium allocation. Short-run timing varies. Keep 33 × 21 under measurement during combat and on physical hardware before increasing resolution. [SDL measurements](bfengine-v0.8-benchmark.json) · [Scripted VM measurements](bfengine-v0.8-replay-benchmark.json)

| Criteria | Evidence and acceptance boundary |
| --- | --- |
| CA-001, CA-002 | Uniform fit and resize handling implemented. The resize and fullscreen experience needs the rebuilt executable on a graphical desktop. |
| CA-003–CA-007 | Automated view checks cover the bottom weapon layer, a shot pose frozen during pause, actual weapon switch and timed reload. Physical recognition remains to be checked. |
| CA-008, CA-009 | Cosmetic enemy events, oriented wall shading and damage/shot lighting are emitted by Brainfuck. Tests verify distinct hit and death state. Physical depth legibility needs review. |
| CA-010 | Compact HUD retains state and the control legend. |
| CA-011, CA-012 | Original victory and defeat outputs match the Immersion replays. The campaign, weapons and boss rules are preserved. |
| CA-013, CA-014 | The artifact contains standard Brainfuck and composes single-character masks. SDL changes cover only presentation. |
| CA-015 | See measured benchmark. Physical motion, latency and sustained 60-second performance remain open. |
| CA-016 | All 67 initial baseline tests passed. After implementation the complete 72-test Python suite passed in 285.944 seconds. |

The one-transparent-layer limit and silhouette resampling from Glyph Geometry remain. A short door effect can take that layer until expiry. These effects needed no additional visibility layer. Profiles above 33 × 21 remain deferred. The independent Linux CSI-u PTY regression remains open.

Local reproducibility points are `restore/bfengine-v0.8.0-presentation` and `restore/bfengine-v0.8.0-immersion-preview`. The renderer and build selector are in `bfdoom/immersion.py` and `bfdoom/build.py`. The host presentation changes are confined to `bfsdl/src/frame.rs` and `bfsdl/src/main.rs`. Tests and measurement tools live in `tests/test_immersion.py` and `tools/`.

## Run in Windows

The generated `build/immersion-medium.bf` is available locally. The artifact has the existing input and frame protocol, so the previously validated executable can exercise the renderer today.

The generated program is 28,705,885 bytes. Its SHA-256 is `a4a850f3b5ccf6fd4f3cda80162e0c861c451881676a0eff796b71db33263236`. Regeneration also produced the original hashes for `doom.bf`, `realtime.bf` and Glyph medium.

```powershell
Get-FileHash .\build\immersion-medium.bf -Algorithm SHA256
& 'C:\path\to\bfsdl.exe' .\build\immersion-medium.bf
```

Use `python -m bfdoom.build --map immersion --profile medium` to regenerate. Choose `legacy` or `low` for the smaller profiles. To include the new canvas fit, build on an authorized Windows x64 machine with current Rust, CMake, MSVC Build Tools and the Windows SDK.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
cargo +stable-x86_64-pc-windows-msvc test --release --locked --manifest-path bfsdl/Cargo.toml
cargo +stable-x86_64-pc-windows-msvc build --release --locked --manifest-path bfsdl/Cargo.toml
& .\bfsdl\target\release\bfsdl.exe --seconds 60 .\build\immersion-medium.bf
```

**W/A/S/D** move, **Q/E** or the mouse turn, **F** or left click fires, **R** reloads, **1/2** switch weapons, **O** opens a keyed door, **Esc** pauses or resumes, **F11** toggles fullscreen, and **X** quits. During physical acceptance, move and fire together, reload and switch weapons, verify the door and enemy animations, then resize and toggle fullscreen. Record active time, FPS, input-to-present, dropped pulses and whether the campaign ended during the interval.
