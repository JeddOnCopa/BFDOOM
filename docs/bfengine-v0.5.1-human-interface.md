# BFEngine v0.5.1 — Human Interface

The host adapter converts terminal events into the [v0.5 byte protocol](bfengine-v0.5-protocol.md). The simulation remains 60 Hz with a 30 FPS presentation target and 17 × 11 raycasting. Brainfuck still resolves aim, movement, damage, ammunition, enemy updates and all game image bytes.

## Baseline

The local working branch is `feature/native-input`. The v0.5.0 restoration ref remains `restore/bfengine-v0.5.0-preview` at `feb3b1183f7d38a67325633b392369db28c675e6`. This implementation is recorded in `restore/bfengine-v0.5.1-native-input`. The 62 Python tests passed in 209.368 seconds at the start of this work.

| Artifact | SHA-256 |
| --- | --- |
| `doom.bf` | `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a` |
| `realtime.bf` | `0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442` |

The [v0.5.0 in-memory render baseline](bfengine-v0.5-validation.md) reported 30.27 FPS including the initial frame, render median 4.049 ms, P95 5.830 ms, maximum 10.099 ms and zero discarded wall-clock ticks. Its retained program and tape totaled 28,096,832 bytes. These were library measurements with a synthetic input client.

## Run in an authorized terminal

```console
cargo build --manifest-path bfvm/Cargo.toml --release --locked
cargo run --manifest-path bfvm/Cargo.toml --release --locked -- --live --metrics realtime.bf
```

Use **W/A/S/D**, **Q/E**, **F**, **R**, **1/2**, **O**, **Esc**, and **X** to move, turn, fire, reload, select, interact, pause and exit. Hold the left mouse button to fire, or use a brief click. Options `--color`, `--sensitivity 2` and `--no-mouse` select color, double the angle units per mouse column, or disable mouse reporting. Physical inputs use no Enter. On terminals without key releases, `--live --line-input` retains the v0.5.0 line commands.

The framebuffer and its line-mode control hint come from the unchanged v0.5.0 artifact. The physical controls are listed above.

| Platform | Input contract and limits |
| --- | --- |
| Windows | The console backend reads key-down/up, focus and mouse records. It saves the exact input and output console modes, enables ANSI output, and restores both modes at exit. A terminal that exposes console records is required. Host-specific focus and mouse delivery require a real session. |
| Linux | The adapter negotiates CSI-u report-all and event-type flags and enables SGR mouse reports and terminal focus events. Physical mode requires successful negotiation. Test an emulator such as kitty directly before adding a multiplexer or SSH. [CSI-u protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) |
| Mouse | Horizontal differences between adjacent terminal events are sent as signed 16-bit deltas. Input sensitivity is applied by Brainfuck. The first sample after resize, focus change or pause establishes an origin. Visible terminal bounds limit travel. |

True relative HID input is a separate integration. Windows Raw Input offers relative motion through a foreground window's `WM_INPUT` messages. A compositor-aware graphical surface would be the corresponding direction on Linux. Both require a surface with explicit focus ownership. The terminal adapter stays within its terminal event stream. [Windows Raw Input](https://learn.microsoft.com/windows/win32/api/winuser/ns-winuser-rawmouse)

Crossterm supplies terminal events and Unix raw mode. The Windows-only `crossterm_winapi` API preserves the console modes, and `ctrlc` converts a delivered interrupt signal to a normal exit request. The program also recognizes Ctrl+C as a raw key event. Gameplay state remains on the Brainfuck tape. Normal exit, handled interrupts and I/O errors follow RAII cleanup. Forced process termination or closure of the terminal host can prevent cleanup.

## Verification and performance

```console
python -m unittest discover -q
cargo fmt --manifest-path bfvm/Cargo.toml --check
cargo clippy --manifest-path bfvm/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path bfvm/Cargo.toml --locked
python tools/bfvm_pty_check.py bfvm/target/release/bfvm --seconds 60 --interrupt signal
```

The last command runs on Linux with a pseudo-terminal and a synthetic CSI-u client. It exercises key up/down, combined input, click, focus, pause, resize and restoration of termios. The Windows and Linux CI configuration retains the raw CLI, replay and complete campaign comparisons. The Linux matrix also includes the PTY checks. A manual CI dispatch includes a 60-second synthetic PTY pass.

On the local Windows host, the Rust all-targets compile check and Clippy covered the Windows backend and test sources. The GNU toolchain could not generate import libraries during the test build. The Linux cross-check was separately blocked when Windows Code Integrity prevented Cargo from executing dependency build scripts for `parking_lot_core`, `signal-hook` and `libc`. The logs reported error 4551 and corresponding Code Integrity events 3077. No hosted runner was available for the unpublished branch. The Rust executable tests, the Linux PTY run and the sustained physical-terminal measurements remain pending.

The combined replay `88018101820400840183018300801e8500` produced identical output, tape and pointer on both Python reference VMs. After 30 ticks the HUD reported `ANGLE 8` and `MAG 5`, confirming that Brainfuck applied doubled sensitivity and consumed one round for a brief click. The Rust test checks that the native event translator emits this exact stream.

For physical validation, launch with `--live --metrics` in an authorized terminal for at least 60 seconds. Hold W while moving the mouse and firing, release keys independently, switch focus, resume, resize the terminal, and exit with Ctrl+C. Save the metrics after the process exits. Compare FPS, discarded wall-clock pulses and retained bytes, and the median, P95 and maximum times for simulation batches, render, presentation and input-to-presentation. The last timing starts at event dequeue and ends at the terminal write and flush. For process memory, sample the game's working set with `Get-Process -Id <pid>` or Linux RSS with `ps -o pid,rss -p <pid>` from another terminal. Hardware-to-screen latency requires an external measurement.

Keep 17 × 11 until the physical terminal test verifies 30 FPS, the input acceptance sequence and recovery of the console. The 25 × 11 experiment remains gated on that result.
