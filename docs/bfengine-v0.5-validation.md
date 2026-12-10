# BFEngine v0.5.0 preview validation

**The Real-Time Disaster** · Eight Instructions Studios

The preview adds the fixed-step campaign in [realtime.bf](../realtime.bf). The [input protocol and design decisions](bfengine-v0.5-protocol.md) describe the timing model, transport contract and balance. Python emits Brainfuck and serves as a reference interpreter. BFVM advances the same byte stream and handles timing, buffering and terminal I/O. Position, collision, aim, weapon and enemy timers, damage, progression and the frame bytes are produced by Brainfuck.

## Restoration and artifact

| Item | Evidence |
| --- | --- |
| Baseline snapshot | `restore/bfengine-v0.4.1` at `8921ebf1eef769b43d3304c2999f24c5b0eff01e` |
| Working branch | `feature/real-time-engine` |
| Preview snapshot | `restore/bfengine-v0.5.0-preview` |
| Turn-based `doom.bf` | SHA-256 `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a`, verified before and after implementation |
| `realtime.bf` | 5,630,604 bytes, all Brainfuck instructions. SHA-256 `0db01d509f1a827e9a479d41e3051f9cd3cb016ebadd943db62abc546c9ee442` |
| Tape footprint | 1,350 cells touched by the rendered benchmark. Runtime configured with 30,000 cells |

```console
python -m bfdoom.build --map realtime --output realtime.bf
python -m unittest discover -q
cargo test --manifest-path bfvm/Cargo.toml --locked --lib --test semantics
python tools/bfvm_compare.py --realtime --library --report docs/bfengine-v0.5-replay-benchmark.json
```

Use `--native PATH` in place of `--library` in an authorized runner with the release CLI. The hosted workflow includes this check and exercises the live line adapter while stdin is still open.

## Regression and traceability

| Function | Evidence |
| --- | --- |
| Baseline | All 53 Python tests passed before changes. The mode, source hash and existing campaign routes are preserved |
| Final Python regression | All 62 tests passed in 598.129 seconds while the replay comparison ran on the same host |
| Fixed ticks, absence of input, large batches | `test_enemies_advance_without_input`, `test_wall_with_large_tick_packet`, Rust clock accumulator test |
| Hold and release, simultaneous movement, normalized diagonal and sliding | `test_held_release_opposites_and_diagonal`, `test_wall_with_large_tick_packet` |
| Rotation, wrap, pause, injected mouse and sensitivity | `test_pause_turn_mouse_and_wrap` |
| Firing cadence, ammunition conservation, reload, pause during reload | `test_fire_cadence_reload_and_pause` |
| Real-time enemy damage and campaign completion | `test_complete_campaign_endings` with two deterministic replays on the three original maps |
| Render frequency and gameplay state | `test_presentation_rate_does_not_change_gameplay` |
| Output, complete tape and pointer | Python differential test and BFVM release-library replay bundle |
| Exact artifact | `test_reproducible_artifact` |
| Terminal state | Rust in-memory ANSI writer test verifies cursor and alternate-screen teardown. Standalone CLI and real terminal still require an authorized runner |

## Benchmark and validation boundary

[Raw measurements and workload hashes](bfengine-v0.5-replay-benchmark.json) record the same inputs and artifact for each runtime. `realtime-render` sends two stationary rotation ticks and one render request per frame for 90 frames. `realtime-ticks` sends 180 diagonal movement ticks without requesting a frame. The two complete campaign replays measure simulation without presentation.

All five replay workloads matched the optimized Python VM and the Rust release library byte for byte on output, tape and pointer. The conventional Python VM also matched the mixed-input replay and both complete campaign endings. The 90-frame Rust replay took 2.178 ms median, 3.509 ms P95 and 3.780 ms maximum per frame, versus 133.619 ms, 254.090 ms and 374.865 ms in optimized Python. The Rust replay retained 28,096,832 bytes for compiled program and tape.

The paced host benchmark executed 180 scheduled ticks and presented 91 frames including the initial frame in about 3 seconds. Including startup, the counter reported **30.27 FPS** with **zero discarded wall-clock ticks**. Input was synthetic and the ANSI sink was in memory.

| Paced host measurement | Samples | Median | P95 | Maximum |
| --- | ---: | ---: | ---: | ---: |
| Simulation batch with event delivery | 180 | 0.026 ms | 0.292 ms | 0.372 ms |
| Render, DDA and HUD | 91 | 4.049 ms | 5.830 ms | 10.099 ms |
| ANSI transformation and memory sink | 91 | 0.007 ms | 0.011 ms | 0.035 ms |
| Synthetic line to presented buffer | 5 | 36.564 ms | 36.744 ms | 36.744 ms |

```console
cargo test --manifest-path bfvm/Cargo.toml --release --locked --lib paced_realtime_session -- --ignored --nocapture
```

The row labeled `rust_library` is a release Cargo test harness run. Its frame times include Brainfuck execution and buffered byte I/O. Memory is the retained compiled program plus tape, excluding process RSS. Physical input, OS repaint and interactive FPS require a live terminal session. The CLI exposes tick-batch, render, presentation and line-to-presentation timings through `--metrics`. The render sample measures DDA, HUD and frame encoding together.

Smart App Control previously blocked locally built unsigned standalone executables in this environment. The [security diagnosis](bfvm-windows-security.md) still applies. All eight Rust semantics integration tests passed earlier in this work. A repeat after the final terminal-only change was blocked before the semantics executable ran, with Windows error 4551. The five Rust unit tests passed on that repeat. The CI configuration is prepared for Windows and Linux execution, including independent CLI processes. Hosted results and physical terminal latency remain pending.

Keep 17 × 11 as the default until the authorized live run verifies 30 FPS, terminal restore behavior and input latency. In the paced benchmark, native render P95 leaves about 27.5 ms of the 33.33 ms frame budget before simulation, real terminal I/O and system jitter. The next terminal milestone is physical key-down/up capture, then relative mouse capture and interruption handling. The 25 × 11 experiment should follow the end-to-end check.
