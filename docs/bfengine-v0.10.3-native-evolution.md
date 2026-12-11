# BFEngine v0.10.3 — Native Evolution

## P0-A

Native Evolution starts at `e198ff6`. The worktree is isolated and retains the previously validated MSVC build recipe. Classic and Hybrid Legacy keep their artifact generators and entry points. The native mode requires a BFN v1 Brainfuck core. [ADR de arquitectura](adr-native-evolution.md)

BFN v1 emits 108 bytes for a four-slot map, once at startup. The eight-byte header carries `BFN\x01`, dimensions, actor count and level count. The rest is a little-endian list of 26 tape addresses followed by six addresses per enemy. Fields include an interleaved six-cell terrain plane, two-byte player axes and tick, camera and combat state, and animation. The VM reaches a pending-input boundary before Rust borrows the tape. Each snapshot validates dimensions, field spans, gameplay ranges, actor coordinates, terrain materials and the solid perimeter. Native requests no BFG frames and sends no render commands to Brainfuck. The VM dispatch quantum bounds work per input batch.

The address table starts at offset 8 and follows the order emitted by `NativeCampaign.descriptor`. Terrain starts at the sentinelless entry address in the descriptor. `terrain(x,y) = base + 6 × (y × (width + 1) + x)`; the explored map lane is one byte later. The x, y and tick values at their respective addresses are little-endian words. Pitch is biased by eight and the tick wraps at 65536. Actor fields are tile x, tile y, HP, kind, animation phase and animation timer. Map dimensions are limited to 4–48 and the snapshot supports four enemies. An incompatible artifact or truncated descriptor fails startup before SDL.

The native DDA uses the quantized BF yaw vector, an independent runtime FOV and perpendicular ray depth. It projects textured walls, a door panel, floor references and depth-tested sprites. Near geometry clamps at one eighth of a tile. SDL presents fixed-aspect RGB buffers. Weapon poses, firing, pickups and shape masks are distinct from the authoritative horizontal trace and vertical impact test. Rust cannot mutate the borrowed tape.

Native particles, audio, physics migration and interpolation remain out of scope. Native rendering uses a display deadline separate from the 60 Hz simulation and reports dropped frame deadlines separately. Frame timing and the desktop controls require the linked SDL build. Local tests use the identical renderer and BFVM without SDL.

## P0-A measurements

Same initial Perspective Lab, 320 × 200, FOV 90, 150 samples, two BF ticks per frame, Windows headless rasterizer. The prior P0-A scene uses the unchanged jump and the first native material dimensions.

| Mode | Rays | P95 frame | P95 DDA/projection | Retained BFVM bytes | Per-frame payload |
| --- | ---: | ---: | ---: | ---: | ---: |
| Perspective & Scale | 33 | 15.154 ms | 14.364 ms | 223728000 | 2463 |
| Native, median of five | 320 | 0.559 ms | 0.019 ms | 36732896 | 0 |
| Native 640 × 360 | 640 | 2.469 ms | See raw data | See raw data | 0 |

Paced Sandbox ran for 60.019 seconds with 3602 simulated frames and no deadlines a full period late. Its P95 was 1.320 ms. This measures the native core and CPU rasterizer. SDL upload, presentation, frame pacing on a desktop and input latency were outside the run. [Raw P0-A data](bfengine-v0.10.3-headless-benchmark.json)

## Build and run

From the Native Evolution worktree, in an approved Windows x64 MSVC developer shell with SDK and CMake:

```powershell
python -m bfdoom.build --map native-evolution --scenario lab
python -m bfdoom.build --map native-evolution --scenario campaign
cargo +stable-x86_64-pc-windows-msvc test --locked --release --manifest-path bfsdl/Cargo.toml
cargo +stable-x86_64-pc-windows-msvc build --locked --release --manifest-path bfsdl/Cargo.toml
& .\bfsdl\target\release\bfsdl.exe --native --resolution 320x200 --fov 90 --rays 320 .\build\native-evolution-lab.bf
```

Use `--hybrid` for a BFG v1 artifact and `--combat-input` for a Classic artifact. Native retains WASD, mouse, Q/E, F, O, R, 1/2/3, Space, left Ctrl, right click, M, Esc and F11. The local workflow prepares CI validation without a push.

## P0-B · Game Feel candidate

`python -m bfdoom.build --map native-evolution --scenario game-feel` builds a 16 × 16 laboratory with a hall, side route, key, pickups, a closed door and one sentry. Perspective Lab remains available as the comparable 32 × 32 reference scene. No historical maps gained rooms or enemies.

Only Native changes the jump impulse, from 7 to 4 subunits per tick. Gravity stays at −1, producing heights `4, 7, 9, 10, 10, 9, 7, 4, 0`. The peak is 10 subunits and contact occurs on tick nine. The second jump request while airborne is consumed. Horizontal speed, body volume, ceiling, weapon cadence and crouch state stay under the same Brainfuck rules. Native F6/F7 move through visual FOV presets without changing the tape.

| Element | P0-A height in tiles | P0-B height in tiles |
| --- | ---: | ---: |
| Wall | 1.50 | 1.23 |
| Door | 1.20 | 0.94 |
| Common enemies | 0.95 | 0.78 |
| The Compiler | 1.50 | 1.24 |
| Pickups | 0.30 | 0.135 |

The common enemy is reduced less than the initial range to retain standing-eye alignment. A tile corresponds to 16 gameplay subunits and to 2 m as an art reference. Door projection uses a fixed lintel and texture frame. DDA depth and the closed-door collision tile remain at their original locations. All vertical hit volumes stay at 16 subunits. Smaller sprites can accept a valid Brainfuck hit outside the visible silhouette. Hitbox tuning, smoothing of crouch transitions, interpolation and changes to acceleration need a subsequent gameplay acceptance pass.

## Build status

The local GNU SDK failed before linking SDL dependencies. The log reports missing CRT and Windows import libraries, including `kernel32`, while compiling a dependency build script. No Windows security policies changed. The workflow is prepared for MSVC. A linked Native executable, desktop frame pacing and physical Game Feel acceptance are pending.

The final P0-B Lab yielded a headless P95 of 0.450 ms over 150 frames at 320 × 200 and 320 rays. The sustained measurement above belongs to P0-A. Native gameplay replay checks passed after the change. They assert that rendering leaves the tape identical, Brainfuck commits health and inventory, the closed door stays solid until a valid interaction, and campaign victory and defeat still run through the core. [Benchmark data and hashes](bfengine-v0.10.3-headless-benchmark.json)

| Artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `native-evolution-lab.bf` | 10509223 | `68dc52e6f061fd106645cd1b60f6bdd138ec61f011147575736cff0cea4e7921` |
| `native-evolution-game-feel.bf` | 10378469 | `234faf8ca363f3d65fa26a9eac687d40370892a9bd37b2ceeaddf1473a0a1319` |
| `native-evolution-campaign.bf` | 10499827 | `47003ace8570fadaa76cfcc435cb726ac0465176ee7727bf06472235d357e18b` |
| `native-evolution-sandbox.bf` | 10440468 | `3564300ec7375e0623d70319d519c0158c422334ed2656c7360b690454fbc9ff` |

Every artifact reproduced byte for byte and contains only standard Brainfuck. The six historical hashes, Beyond 256 medium and the Visual Evolution hybrid campaign also matched.

Each BFN artifact contains the core and one initialized scenario. A separate `core.bf` would duplicate the program without making the lab executable on its own. The P0-A binaries used for the sustained and comparison measurements remain in `build/native-evolution-p0a/`.

Captures in `build/native-evolution-captures/` contain raw output of the Rust renderer at matching Lab conditions, Game Feel Lab, a near door, jump and crouch. They are headless captures. The launcher remains at 30 FPS scheduling until SDL and input latency can be assessed. The benchmark's synthetic 60 Hz run does not establish desktop 60 FPS.

The 11 isolated BFSDL tests passed, including invalid descriptors, solid depth occlusion and FOV switching. The standalone Rust harness passed 10 tests, with overlap in renderer tests. Its campaign differential rendered every first or seventh input packet. Victory and defeat matched byte for byte, including final tape and pointer. All 105 Python tests passed, comprising 102 historical and three Native-specific cases. The complete Cargo suites on this revision remain pending because local SDL dependency builds failed before link.

For headless reproduction, build `tools/visual_benchmark.rs` with the same toolchain as the cached `font8x8` rlib. The root-level `build/native-evolution-benchmark.exe` is the local headless harness. It accepts artifact, mode, frames and optional PPM destination. Modes `320` and `native320` compare the two renderers at equivalent resolution. Set `BFENGINE_BENCH_PACED=1` and use 3602 frames on the safe Sandbox to reproduce the synthetic 60 Hz run.

## Recovery

The local checkpoints are `9a6323c` for architecture, `597e524` for the bridge, `be26c29` for the raycaster, `76a3fc7` for Native rendering and `dd059b4` for Game Feel. The final checkpoint is `restore/bfengine-v0.10.3-native-evolution`. The verified bundle is `build/bfengine-v0.10.3-native-evolution.bundle`. No branch was published or merged.
