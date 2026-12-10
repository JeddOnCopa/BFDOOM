# BFEngine v0.9.0 — Expansion

Eight Instructions Studios · BFDOOM

## Baseline and scalability

The Product Owner completed Immersion on Windows with a victory, 99 displayed turns, 18 shots and five kills. The underlying Immersion remains at `1c52e39`, with Glyph Geometry at `a3cc2b4` and the SDL presentation checkpoint at `45710de`. Expansion is an optional program on `feature/expansion`.

The existing engine stores both the flattened tile index and each Q4.4 coordinate in one byte. For a square map of side `w`, the highest tile index is `w²−1` and the center of the last interior tile is `16(w−2)+8`. Both must fit in 0–255. This bound applies before testing performance.

| Experiment | Grid | Enemies | Highest index | Last interior center | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| A | 16 × 16 | 4 | 255 | 232 | Implemented, tested and measured |
| B | 24 × 24 | 6 | 575 | 360 | Address and coordinate wrapping prevent a valid run |
| C | 32 × 32 | 8 | 1023 | 488 | Same representability limit |
| D | 40 × 40 | 12 | 1599 | 616 | Same representability limit |
| E | 64 × 64 | 20 | 4095 | 1000 | Same representability limit |

The larger profiles need a two-byte position format, wide array addressing, revised DDA ranges, and a separate scaling pass for entity lookup. Their FPS and memory costs remain unmeasured. A supports 256 map tiles, four live enemies and up to about 19.8 tiles of geometric ray length in the open interior. The DDA steps until solid geometry. Eight perpendicular depth boundaries control visual size and saturate the far silhouette into its minimum band. The byte limit bounds positions, while the last depth band bounds resolution of the far size cue.

## Campaign candidate

Each prototype level uses the measured 16 × 16 profile. All three preserve the established enemy hit points, attack intervals, weapon stats and pickup values.

| Level | Plan | Enemies | Proposed pickup placement |
| --- | --- | --- | --- |
| Transit Hall | Wide east–west transit room, structural columns and linked north and south passages | Four sentries | Two bullet pickups and one medkit |
| Split Galleries | Central encounter lane, two bypasses and a keyed side gallery | Stalker, two sentries, tank | Shotgun, shells, bullets, key and medkit |
| Compiler Court | West preparation recess that opens into a broad arena with flanking space, columns and an east exit | Three sentries and The Compiler | Two shell pickups, bullets and medkit |

The map coordinates, wall segments, pickups and starting positions are in [the Expansion level source](../bfdoom/expansion.py).

Pickup placement is a campaign proposal for approval. The program uses the existing pickup mechanics and quantities per item. Armor, barrels and terminals remain design candidates. A future terminal glyph `T` would conflict with the tank. Architectural columns are solid existing wall tiles made of `W`. Enemy activation stays on the original periodic Brainfuck schedule. Damage still requires adjacency, and the central shot still traces to the first blocking target. Proximity gating would change encounter timing and needs balance approval and separate replay tests.

Sparse ceiling ribs, floor courses and the deeper size bands add distance references. Wall and entity glyph identities, Immersion animation masks and the input/output protocol carry over. The minimap shows all 256 tiles. A direct Brainfuck traversal of its existing lanes reduced the generated medium program from about 77 MB to 26 MB, retaining the original terrain and clearing transient actor markers each frame.

## Build, test and play

The local generator has produced `build/expansion-medium.bf`. The existing Windows SDL package can present the new game because the frame and input protocols are unchanged.

```powershell
python -m bfdoom.build --map expansion
& "$env:USERPROFILE\Desktop\BFEngine-v0.6.1-x86_64-pc-windows-msvc\bfsdl.exe" .\build\expansion-medium.bf
python -m unittest discover -q
```

W/A/S/D move, mouse or Q/E turn, F or left click fires, R reloads, 1/2 selects, O opens a keyed door, Esc pauses, F11 toggles fullscreen and X quits.

The existing executable carries its original SDL layout. For the Immersion scale-to-fit and resize code, use a Windows developer shell with an authorized MSVC installation, Windows SDK and CMake. Run the release tests and build, then check the physical aspect ratio in normal, resized and fullscreen windows. The local machine still lacks the required MSVC development environment. The existing Windows policy remains in place. [Immersion presentation and compile instructions](bfengine-v0.8-immersion.md)

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
cargo +stable-x86_64-pc-windows-msvc test --release --locked --manifest-path bfsdl/Cargo.toml
cargo +stable-x86_64-pc-windows-msvc build --release --locked --manifest-path bfsdl/Cargo.toml
& .\bfsdl\target\release\bfsdl.exe --seconds 60 .\build\expansion-medium.bf
```

## Evidence and acceptance

```powershell
python tools/benchmark_glyph.py 'C:\path\to\bfsdl.exe' --expansion --seconds 5 --report docs/bfengine-v0.9-sdl-benchmark.json
python tools/benchmark_expansion_replays.py --report docs/bfengine-v0.9-replay-benchmark.json
```

The short SDL comparison exercises the same old executable on both programs with dummy/software and 33 × 21. The scripted CPU replay uses explicit Brainfuck ticks for exploration, repeated combat and the boss arena, with no native scheduler or physical I/O. The replay report measures simulation batches and render time separately. SDL reports FPS, retained VM memory and discarded wall-clock ticks.

| Matched 5-second Windows SDL dummy run | Program bytes | Retained VM bytes | Render median / P95 / max | Tick batch P95 | FPS | Dropped |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Immersion, 8 × 8 | 28,705,885 | 72,741,024 | 11.519 / 19.566 / 22.172 ms | 0.063 ms | 30.00 | 0 |
| Expansion A, 16 × 16 | 26,292,453 | 73,083,184 | 12.440 / 22.943 / 27.935 ms | 0.073 ms | 30.00 | 0 |

Generation took 347 ms and optimized Python compilation took 10.52 s in the scripted run. The 16 × 16 layout uses 10,987 tape cells within the usual 30,000-cell option. The retained Rust figure includes the program and tape. An earlier minimap emitter retained 173,832,544 bytes in the preliminary 16 × 16 SDL run.

The no-input SDL run kept the window open 60.002 seconds. The player died after 23.001 active seconds, with 690 frames, 1,380 ticks, 30.00 effective FPS, 25.487 ms render P95 and zero discarded pulses before defeat. The scripted campaign reached all 13 requested frames over 3,950 explicit ticks (65.83 seconds of simulated time), including 3,072 exploration ticks. Its large simulation batches mix different numbers of ticks, so their CPU timings describe batch cost. [Matched SDL data](bfengine-v0.9-sdl-benchmark.json) · [Idle run log](bfengine-v0.9-sdl-idle.txt) · [Scripted data](bfengine-v0.9-replay-benchmark.json)

The generated medium SHA-256 is `9771fd6656b33d39381eaf8de555b00d3a2e1779d71572889b97364277f6cb87`. Physical 60-second play and actual input-to-present latency remain open.

| Criteria | Evidence |
| --- | --- |
| CA-001–CA-004 | Three larger layouts and four active enemy slots. Replays cross the full hall and gallery and enter the arena. Maneuverability needs physical review. |
| CA-005 | The depth bands, floor and ceiling reference courses are implemented. Interpretability needs physical review. |
| CA-006 | Compiler Court has a preparation recess and a wider connected arena. |
| CA-007, CA-008 | Immersion effects and Glyph Geometry remain in the generated renderer. Earlier programs regenerate with the same SHA-256. |
| CA-009, CA-010 | Victory and defeat fixtures exercise the three-level candidate and the boss. |
| CA-011, CA-012 | The original 72 tests passed in 271.627 seconds. The final suite passed all 76 tests in 275.549 seconds, including victory and defeat at 33 × 21, far-perimeter collision, high-index minimap markers and opcode integrity. |
| CA-013 | See the matched short SDL run and scripted load. Sustained physical FPS, input latency and resized/fullscreen acceptance need a new desktop session. |
| CA-014 | Eduardo retains responsibility for audio. The patch adds no playback, assets or dependencies. |

The single transparent layer and clipped-silhouette resampling still apply. The Linux terminal CSI-u PTY failure is separate from SDL and remains open.

The local restoration sequence is `restore/bfengine-v0.9.0-grid16` followed by `restore/bfengine-v0.9.0-expansion-preview`. Generated programs live under the ignored `build/` directory.
