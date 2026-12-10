# BFEngine v0.5.2 — Breaking the Chains

## Build diagnosis

The local Rust host and Cargo are both 1.100.1, with the `x86_64-pc-windows-gnu` host toolchain and the Linux GNU standard-library target. The installed GNU bundle contains `dlltool.exe`, `ld.exe` and a linker-only GCC. Its bundled README identifies that GCC as linker-only. Neither `as.exe` nor `x86_64-w64-mingw32-as.exe` resolves on PATH or appears in the bundle.

The previous native build first reported a missing `dlltool.exe`. With the bundled directory on PATH it reached `dlltool`, which failed at `CreateProcess` while generating a Kernel32 import library for `windows-sys` and `parking_lot_core`. A missing assembler is the leading explanation, consistent with GNU's documented assembler subprocess. The available log does not name that subprocess, so this remains a diagnosis to confirm with a complete MinGW toolchain on an approved machine. [GNU Binutils manual](https://sourceware.org/binutils/docs/binutils/dlltool.html)

Application control is a separate blocker. Windows Code Integrity event 3077 identified Cargo build scripts for `parking_lot_core`, `signal-hook` and `libc`, with error 4551 observed before execution during the cross-check. A complete GNU installation or an MSVC linker addresses build prerequisites. Permission to execute the resulting build scripts and executables is still required. [Local security diagnosis](bfvm-windows-security.md)

The Visual Studio installer discovery query returned no instance with the x64 C++ tool component. The standard Windows SDK library location, developer-shell variables and PATH yielded no MSVC linker or SDK, and Rustup has no MSVC toolchain installed. Prefer an approved Windows runner with Visual C++ x64 Build Tools and a Windows SDK. [Microsoft Rust setup](https://learn.microsoft.com/en-us/windows/dev-environment/rust/setup)

`cargo metadata --format-version 1 --locked --offline --manifest-path bfvm/Cargo.toml` resolved the lockfile locally. BFVM declares Rust 1.74. The direct dependencies in the lockfile are Crossterm 0.29.0, Ctrl-C 3.5.4 and the Windows-only Crossterm WinAPI 0.9.1. The metadata declares Rust 1.63 for Crossterm and 1.71 for Ctrl-C. The complete minimum-version build has yet to be verified. The workspace and Cargo home checks found no linker override in the inspected configuration, and no linker override variables were set.

## Reproduce on an authorized machine

From the repository root on Windows, use an approved x64 Visual Studio Developer PowerShell with Build Tools and the Windows SDK available.

```powershell
Get-Command cl.exe, link.exe
rustup toolchain install stable-x86_64-pc-windows-msvc --profile minimal
cargo +stable-x86_64-pc-windows-msvc test --locked --manifest-path bfvm/Cargo.toml
cargo +stable-x86_64-pc-windows-msvc build --release --locked --manifest-path bfvm/Cargo.toml
& .\bfvm\target\release\bfvm.exe --live --metrics realtime.bf
```

The example uses Cargo's host output layout. The CI matrix passes `--target` explicitly, so its artifacts and commands use `bfvm/target/<target>/release/`. On approved x86-64 Linux, use a compiler and system linker plus a terminal with CSI-u key-release reporting for native play.

```bash
cargo +stable test --locked --manifest-path bfvm/Cargo.toml
cargo +stable build --release --locked --manifest-path bfvm/Cargo.toml
python tools/bfvm_pty_check.py bfvm/target/release/bfvm --seconds 60 --interrupt signal
bfvm/target/release/bfvm --live --metrics realtime.bf
```

Use `--live --no-mouse --metrics` for physical keyboard play or `--live --line-input --metrics` for conventional line input. In line mode enter `hold w`, `hold`, `act f`, `act r` or `quit`. The independent Python fallback is the turn-based `python -m bfdoom`.

The GitHub Actions matrix explicitly selects Windows MSVC and Linux GNU, records compiler and locked dependency information, and runs CLI/replay tests on both. Linux exercises the PTY path and a manual dispatch adds a sustained 60-second synthetic session. The cached remote main tree lacks BFVM, and there was no authorized runner connected to this local branch. Once the repository owner has made this revision available on an approved GitHub ref, select that ref under **Actions → CI → Run workflow**.

## Relative mouse evaluation

Terminal mouse events report coordinates in the console or terminal window. BFVM's conventional adapter sends differences between those coordinates, so the stream stops changing at the edge. Keep this mode alongside the physical keyboard fallback.

The preferred candidate for a dedicated terminal-style window is SDL3's relative mode. It exposes horizontal relative deltas and supports continuous motion at the window boundary while focused. A window adapter can present the existing ASCII framebuffer and encode mouse events using opcode `82`. The Brainfuck artifact retains heading wrap and sensitivity. Native Windows Raw Input is another candidate, using foreground `WM_INPUT` on an application-owned window. Its focus and message-loop integration would be platform-specific. [SDL3 relative mode](https://wiki.libsdl.org/SDL3/SDL_SetWindowRelativeMouseMode) · [Windows Raw Input](https://learn.microsoft.com/windows/win32/inputdev/about-raw-input)

For a dedicated-window prototype, enable capture only while focused and unpaused, disable it before pause or exit, clear held keys and buttons on focus loss, and discard stale motion before recapture. Preserve event order around clicks and pause. Keep the same 17 × 11 artifact and the existing terminal launcher. The SDL window remains a design candidate pending an authorized graphical test environment.

## Acceptance evidence

| Layer | Evidence |
| --- | --- |
| Artifacts | Both SHA-256 values match the [v0.5.1 baseline](bfengine-v0.5.1-human-interface.md). The game sources and 17 × 11 artifact are unchanged. |
| Python regression | All 62 tests passed in 166.964 seconds. A separate simulation replay exercised 3,600 ticks of the sustained harness input pattern with full health in the safe starting-map row. |
| Rust compile check | Windows all-target Clippy and formatting passed locally with Rust 1.100.1. Linking executables is blocked by the toolchain issue above. |
| Relative input protocol | Both Python VMs agreed byte for byte on output, tape and pointer for replay `81018201018201018201018401801e81008500`. Three input deltas of +257 wrapped to heading 3 and one shot left five rounds. This verifies the Brainfuck contract a relative backend would use. |
| Automated PTY | The harness requests CSI-u capability, drives movement, firing and resize, sends focus loss and pause events, and checks restoration after normal exit, Ctrl+C or SIGINT. The sustained path also sends periodic aim, fire and reload events and reports frame delivery over the measurement interval. Execution awaits CI. |
| Physical | Unlimited mouse capture and a 60-second interactive session are still pending. Synthetic key and mouse reports cannot establish physical capture, compositor behavior or input-to-photon latency. |

For a real session, keep the terminal open for at least 60 seconds. Hold W, move and fire simultaneously, then reload while enemies continue. Switch focus with a key and mouse button held. Refocus, resume and verify that movement starts only after a fresh press. Verify capture release on pause and restoration on Ctrl+C and normal exit. Save `--metrics` output with FPS, dropped wall-clock ticks and the input-to-present, tick, render and write timing distributions. BFVM's input timing starts at dequeue and ends at the write and flush. Validate turning through several full revolutions on the dedicated relative input backend before calling the principal criterion met.

Local restoration refs are `restore/bfengine-v0.5.1-native-input` and `restore/bfengine-v0.5.2-build-validation`.
