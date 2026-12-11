# BFEngine v0.10.1 — Visual Evolution

Visual Evolution adds a pixel presentation path to Beyond 256. Brainfuck still owns the world simulation and every spatial decision. Rust and SDL3 consume BFG v1 projected coverage and compose the output pixels. Maps keep their existing collision geometry, enemy logic and combat constants. The original glyph silhouettes also supply coverage for the pixel enemies, pickups and weapon poses.

## Audit and boundaries

The base is `7eb2e4c` on `feature/beyond-256`. The Beyond 256 bundle verified in Git. The legacy glyph pipeline already produces a composed 33 × 21 coverage and foreground grid with wall depth bands, actor masks, weapon masks and resolved occlusion. Visual Evolution serializes that grid with material and light identifiers. Keeping that boundary preserves the DDA, render positioning and clipping without moving decisions into the client.

The legacy artifact generators retain their original hashes. No code in BFVM changes. The SDL event adapter keeps horizontal rotation at 256 orientations. Pitch uses a Brainfuck byte and a saturating relative-input extension. Firearms apply the vertical check after the historical center ray selects the first horizontal target. At neutral standing height the original gameplay corridor is unchanged. Melee and contact guard retain their horizontal tests.

- [Hybrid responsibilities](adr-visual-hybrid-architecture.md)
- [BFG v1 byte layout and limits](adr-visual-graphics-protocol.md)
- [Pitch and input transport](adr-visual-pitch.md)
- [Vertical impact rule](adr-visual-vertical-impact.md)
- [Original assets and licenses](../bfsdl/ASSETS.md)

## Modes and controls

| Selection | Purpose |
| --- | --- |
| Classic | ASCII simulator and presentation, with the existing input protocol and horizontal attack |
| Hybrid | Material-based rendering with new pitch and vertical firearm checks |
| Sandbox | Single technical 24 × 24 Boundary Lab |
| Benchmark | Single 32 × 32 Extended Arena with identical geometry in both modes |
| Campaign | Three original Combat & Momentum maps and transitions. The Compiler remains in level three |
| Boss Arena | Existing third map with a nearby start and The Compiler as the only enemy |

The Classic and Hybrid draw modes are selected at launch. In Hybrid, **M** toggles the fixed-size minimap. All original Combat & Momentum bindings are retained. Mouse Y adjusts pitch. The defaults are one yaw unit per X unit and 0.12 pitch steps per Y unit. Use `--sensitivity-x`, `--sensitivity-y`, `--invert-y`, `--reduced-effects` and `--resolution` as needed.

## Build and run

From an authorized Windows x64 MSVC developer shell with the C++ tools, Windows SDK and CMake:

```powershell
python -m bfdoom.build --map visual-evolution --visual-mode hybrid
python -m bfdoom.build --map visual-evolution --visual-mode classic
cargo +stable-x86_64-pc-windows-msvc test --locked --release --manifest-path bfsdl/Cargo.toml
cargo +stable-x86_64-pc-windows-msvc build --locked --release --manifest-path bfsdl/Cargo.toml
& .\bfsdl\target\release\bfsdl.exe --hybrid --resolution 240x150 .\build\visual-evolution-hybrid.bf
& .\bfsdl\target\release\bfsdl.exe --combat-input .\build\visual-evolution-classic.bf
```

Generate the historical campaign in Hybrid with `python -m bfdoom.build --map visual-evolution --scenario campaign`. Run `build/visual-evolution-hybrid-campaign.bf` with `--hybrid`. The previously built v0.9.1 executable can run Classic. Hybrid needs the new decoder.

## Test evidence and captures

The complete Python run passed **96 tests** in 488.821 seconds, comprising the 91 historical tests and five Visual Evolution tests. The five new cases also passed after the visual door material refinement. Seven standalone Rust tests passed. The linked SDL test harness remains pending on MSVC.

The Python cases cover header, map and HUD, camera limits in both directions, ignoring pitch while paused, vertical aim above and below, aiming while crouched and airborne, framed interaction feedback, campaign progression through all three levels, and both endings. Rust model tests cover strict BFG decoding, material validation, rasterization, resizing geometry and loss of fractional input on focus changes.

Native captures are in `build/visual-captures/`. They come from the same Rust BFVM and RGB rasterizer used by the application, without the SDL window. The fixture names identify the corridor, closed door, arena, pitch above and below, crouch, weapons and boss arena. Viewport scaling, mouse capture, event-to-screen latency and window behavior still need a linked SDL build and desktop session.

The local GNU SDK failed during dependency builds. Its `dlltool` failed to launch its assembler subprocess and its linker lacked the CRT and Windows import libraries. No installed MSVC C++ x64 toolchain was found. No security settings changed. The local workflow `.github/workflows/visual-evolution.yml` is ready for MSVC builds, regression tests and dummy presentation in an authorized runner. This revision has not been published.

To reproduce the headless measurements with the same Rust toolchain used for the MSVC build:

```powershell
$font = (Get-ChildItem .\bfsdl\target\release\deps\libfont8x8-*.rlib | Select-Object -First 1).FullName
rustc +stable-x86_64-pc-windows-msvc --edition 2021 -O --extern "font8x8=$font" .\tools\visual_benchmark.rs -o .\build\visual-benchmark.exe
python .\tools\measure_visual.py .\build\visual-benchmark.exe --report .\build\visual-benchmark.json
python -m unittest discover -q
```

## Known limitations

- The view has 33 ray samples. Increasing presentation resolution improves pixel detail and scaling. It preserves the projected coverage resolution.
- Materials use screen-space patterns. Floor and ceiling have distinct shading and patterns. World-space texture mapping and continuous floor projection remain future work.
- The horizon shift is quantized in two pitch-step increments. At vertical extremes the projected geometry shears. The vertical firearm check uses the first occupied tile at its entry face rather than multiple vertically transparent candidates.
- Original silhouettes constrain the initial sprites. The art, native SDL timing and complete physical acceptance still require founder review.

## Native measurements and integrity

Each profile uses 150 headless samples of the same 32 × 32 scene and two simulation ticks per frame. The timing boundary between Brainfuck projection and serialization is the first byte of output. There is no SDL frame upload or display latency in these numbers.

| Profile | Total median / P95 / max (ms) | BF projection P95 | BF serialization P95 | Decode P95 | Pixel composition P95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Classic BF | 16.49 / 33.33 / 39.86 | 31.20 | 2.30 | — | — |
| Hybrid 160 × 100 | 15.33 / 17.13 / 49.69 | 16.68 | 0.32 | 0.009 | 0.153 |
| Hybrid 240 × 150 | 17.38 / 25.78 / 38.35 | 25.20 | 0.41 | 0.014 | 0.477 |
| Hybrid 320 × 200 | 15.58 / 18.01 / 24.15 | 17.18 | 0.33 | 0.010 | 0.574 |

The Hybrid payload is 2463 bytes per frame and the VM retained 107079648 bytes. Simulation batches had P95 values below 0.05 ms in the idle scene. Run-to-run variation in VM projection at a fixed ray count explains why the larger output sometimes has a lower total. Use 240 × 150 as the provisional default until linked SDL and desktop timings are available. [Measurements and artifact inventory](bfengine-v0.10.1-native-benchmark.json)

| Default Sandbox artifact | Bytes | SHA-256 |
| --- | ---: | --- |
| `visual-evolution-classic.bf` | 32922497 | `40affb6bcf7cc0ee70722253157b732465642b9b077c97e45c4ff281f5bae96b` |
| `visual-evolution-hybrid.bf` | 35041931 | `b7c46af5a7a16bcd45352c0f3d122bf9a3fea45d542f64e121dc6aae648e66bd` |

## Recovery

Local checkpoints are `becd81d` for the protocol, `36e0e46` for the integrated rasterizer, `3f60030` for mouse look and the final `restore/bfengine-v0.10.1-visual-evolution`. The branch `feature/visual-evolution` and all four checkpoints are included in `build/bfengine-v0.10.1-visual-evolution.bundle`.
