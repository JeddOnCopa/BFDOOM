# BFEngine v0.6.0 — Beyond the Terminal

BFSDL is a separate executable under `bfsdl/`. It uses BFVM to run the existing `realtime.bf` at 60 simulation ticks/s and requests a frame every two ticks. BFSDL decodes the same form feed, ASCII, SGR foreground colors and record separator used by the terminal frontend. The window draws the emitted characters using an 8 × 8 monospaced bitmap. Resizing scales and centers the character grid. The 17 × 11 raycast inside that grid remains part of the Brainfuck artifact.

## Build and run

Use a current stable Rust, CMake and an authorized native C toolchain. On Windows use an x64 Visual Studio Developer PowerShell with the MSVC Build Tools and Windows SDK. On Linux install a C compiler and window-system development packages. The GitHub Actions SDL job lists its Ubuntu packages.

```powershell
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
cargo +stable-x86_64-pc-windows-msvc run --manifest-path bfsdl/Cargo.toml --release --locked -- realtime.bf
```

```bash
cargo +stable run --manifest-path bfsdl/Cargo.toml --release --locked -- realtime.bf
```

Hold **W/A/S/D** to move. Aim with the mouse or **Q/E**. Use left click or **F** to fire, **R** to reload, **1/2** to select and **O** to interact. **Esc** pauses and releases the mouse. **F11** toggles fullscreen. **X** or closing the window exits. Losing focus clears held inputs and pauses the game. Return to the window and press Esc to resume. Use `--no-mouse` for keyboard-only play, `--mono` for monochrome, and `--fullscreen` to start fullscreen.

The launcher captures mouse motion with SDL's relative mode and sends its horizontal delta as opcode `82`. It carries fractional deltas between events and clears that carry on pause and focus loss. Brainfuck owns sensitivity and heading wrap. SDL relative mode is designed to continue reporting deltas at window edges. The hardware path still requires a physical session. [SDL relative mouse mode](https://wiki.libsdl.org/SDL3/SDL_SetWindowRelativeMouseMode)

The terminal option is still available with `cargo run --manifest-path bfvm/Cargo.toml --release --locked -- --live realtime.bf`. Both Python VMs remain available, and `python -m bfdoom` runs the turn-based campaign.

## Dependencies and licensing

| Dependency | License and purpose |
| --- | --- |
| BFVM | Project MIT license. Executes Brainfuck and supplies the fixed-rate clock used by both frontends. |
| `sdl3` 0.22.1 | MIT Rust bindings for windowing, focus, keyboard, mouse and presentation. |
| SDL 3.4.22 | zlib license. Built from the locked `sdl3-src` package and linked statically through `sdl3-sys`. CMake and the platform C toolchain build the library. |
| `font8x8` 0.3.1 | MIT crate. The Basic Latin bitmap derives from public-domain 8 × 8 glyphs, as credited in its source. The frontend uses only this bitmap and requires no separately installed font. |

The existing BFVM terminal dependencies remain in the dependency graph. BFSDL adds no audio or font-rendering subsystem beyond those listed. Cargo.lock records the exact dependency graph. [SDL license](https://www.libsdl.org/license.php) · [Font source](https://gitlab.com/saibatizoku/font8x8-rs)

## Validation and performance

```console
python -m unittest discover -q
cargo test --manifest-path bfsdl/Cargo.toml --locked
cargo run --manifest-path bfsdl/Cargo.toml --release --locked -- --seconds 60 realtime.bf
```

The test suite covers the held-key mask, click edges, focus loss, pause, fractional relative deltas and ASCII/SGR layout. The replay test feeds simultaneous movement, five relative deltas of +257 and a click through BFVM. It compares the SDL input transport with the terminal byte-stream device on the complete output, tape and pointer, then checks the decoded color, heading and magazine.

The CLI prints elapsed time, presented frames, FPS, ticks, discarded wall-clock ticks and retained VM program/tape bytes. It also reports median, P95 and maximum for simulation batches, Brainfuck render, SDL frame conversion and presentation, and event dequeue to present. The retained byte count excludes the process working set, SDL surfaces, driver allocations and GPU memory. The input measurement ends when SDL presentation returns, before any display scanout.

The Linux and Windows CI job builds and runs the tests. Its dummy video-driver smoke test exercises SDL drawing and output without physical hardware. A manual dispatch adds a sustained 60-second headless run and saves the logs. For physical acceptance, run the command above on a graphical desktop. Hold W while moving the mouse through several complete revolutions and firing, then release and reload. Switch focus during motion, resume, resize and toggle fullscreen. Preserve the metrics and record the OS and video driver.

### Local evidence

The local Windows GNU environment still lacks the complete support tools described in the [v0.5.2 report](bfengine-v0.5.2-breaking-the-chains.md). The SDL Cargo check stopped while compiling native dependency prerequisites because `dlltool.exe` was unavailable on PATH. No authorized hosted runner or graphical session was available here. SDL build execution, physical relative mouse capture and a measured 60-second SDL session remain pending. Prior terminal measurements apply to the terminal baseline.

All 62 Python tests passed in 295.085 seconds. The two dependency-free Rust tests for the input and frame models also passed. Both Python VMs independently agreed on output, tape and pointer for the SDL replay's packet sequence, including heading 5, a five-round magazine and the cyan HUD. The SDL-linked Rust replay and window smoke test await CI.

| Brainfuck artifact | SHA-256 |
| --- | --- |
| `realtime.bf` | `0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442` |
| `doom.bf` | `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a` |
