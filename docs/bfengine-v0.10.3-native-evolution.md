# BFEngine v0.10.3 — Native Evolution

## P0-A

Native Evolution starts at `e198ff6`. The worktree is isolated and retains the previously validated MSVC build recipe. Classic and Hybrid Legacy keep their artifact generators and entry points. The native mode requires a BFN v1 Brainfuck core. [ADR de arquitectura](adr-native-evolution.md)

BFN v1 emits 108 bytes for a four-slot map, once at startup. The eight-byte header carries `BFN\x01`, dimensions, actor count and level count. The rest is a little-endian list of 26 tape addresses followed by six addresses per enemy. Fields include an interleaved six-cell terrain plane, two-byte player axes and tick, camera and combat state, and animation. The VM reaches a pending-input boundary before Rust borrows the tape. Each snapshot validates dimensions, field spans, gameplay ranges, actor coordinates, terrain materials and the solid perimeter. Native requests no BFG frames and sends no render commands to Brainfuck. The VM dispatch quantum bounds work per input batch.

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
