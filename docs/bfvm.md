# BFVM 0.4.1

BFVM is a standalone, dependency-free Cargo package under `bfvm/`, released under the repository's MIT license. The ordinary entry point reads the provided Brainfuck source and operates only on byte cells, instruction pointers, and byte I/O. BFEngine rules, camera, rendering, movement, damage, inventory, and progression remain in the artifact.

## Run and verify

```console
cargo run --manifest-path bfvm/Cargo.toml --release --locked -- doom.bf
cargo test --manifest-path bfvm/Cargo.toml --locked
cargo fmt --manifest-path bfvm/Cargo.toml --check
cargo clippy --manifest-path bfvm/Cargo.toml --locked --all-targets -- -D warnings
```

Use `--raw` to emit bytes unchanged. `--cells N` requests a positive tape capacity. `--state PATH` stores the final pointer as a little-endian unsigned 64-bit integer followed by the entire tape. EOF stores zero. Diagnostics report zero-based positions in the filtered instruction stream. `--metrics` writes counters and times to stderr. An optional `--frame-end HEX` marks frames by a caller-selected byte sequence.

## Decisions

| Module | Responsibility |
| --- | --- |
| `parser` | Filter source to the eight commands |
| `compiler` / `ir` | Resolve bracket targets and retain normalized source spans |
| `optimizer` | Fuse additive pointer blocks, fold terminating linear loops and identify scans |
| `vm` / `memory` | Safe tape and byte dispatch, fault replay, pausing, and counts |
| `io` / `terminal` | Buffered bytes, terminal redraw and explicit EOF or pending input |
| `diagnostics` / `benchmarking` | Fault details, frame markers and offline region attribution |

Straight-line regions preserve minimum and maximum intermediate pointer excursions even when offsets cancel. Edits at the same relative cell accumulate modulo 256 and cancel where appropriate. If a range would cross the tape, the original block is replayed until its exact failing move, preserving preceding writes. A skipped loop never validates an unvisited body. A returning linear loop with odd source-cell delta has a unique termination count modulo 256. That count drives clear or grouped transfer operations. Even-delta loops preserve their branches. A scan superinstruction executes stride transitions only while the original condition is nonzero. No unsafe blocks or game-specific instructions are used.

`Device` separates input and output from execution. A host can return `Pending` and resume the same instruction later. `Vm::resume` can yield between IR dispatches, including after a caller-selected quantum. A future host can supply tick, keyboard, mouse, or network packets through that interface and consume output with a frame sink. A linear fold or scan is one dispatch, so a quantum is a scheduling budget and not a precise time deadline. The included terminal adapter uses the terminal's normal, potentially line-buffered input mode. It does not activate raw keyboard mode or capture mouse events.

## Comparisons and profiling

```console
cargo build --manifest-path bfvm/Cargo.toml --release --locked
python tools/bfvm_compare.py --native bfvm/target/release/bfvm --full
python tools/bfvm_compare.py --library --full
python tools/profile_bfvm.py --native bfvm/target/release/bfvm
```

Use `.exe` on Windows. The library mode uses an explicit Cargo release test fixture and does not launch the CLI executable. It compares output, full tape, and pointer against both Python VMs for seeded bounded programs, 256 angular rays and optional complete campaigns. The CLI mode checks direct launch and reports a failure if the platform denies it. There is no automatic fallback. For the local launch issue, see the [Windows report](bfvm-windows-security.md).

The benchmark uses each implementation's own emitted frame boundaries. First-frame intervals start after tape creation. Retained bytes estimate tape and compiled representation storage, separate from OS working set. Python's dispatch counter uses its optional budget mechanism and adds instrumentation overhead. FPS is the reciprocal of frame median with input scripted and output buffered, without terminal repaint or a simulation clock. Measurements from the Rust library harness and the executable are distinct.

Profiling annotates build-time emission spans on the same artifact. Source counts include the iterations represented by folded loops. Pointer instructions are also shown as an overlapping subset. Category rows attribute exclusive dispatch work and record emitted entry offsets and unique visited addresses. Profile boundaries stop fusion across different regions and timing picks up observer overhead, so the attribution run is separate from release timings.

The initial profile identified per-byte multiplication, comparison and division as the largest native execution costs, while pointer moves comprised most source instructions. The optional radix-16 build replaces the first pair of DDA products and their initial borrow conversion. It leaves all crossings, thresholds, and visuals invariant on equivalent inputs. Its entry point is:

```console
python -m bfdoom.build --map angular-optimized --output optimized.bf
```

The default artifact remains SHA-256 `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a`. The restoration reference is `restore/bfengine-v0.4.0`. Future work can measure lookup caching and map lane locality in Brainfuck, then use separate simulation ticks and optional frame presentation without shifting game state into a host.

## Verified first-frame benchmark

Five first-frame comparisons used the same shipped artifact, the input byte `x`, and the same controls-line boundary. Native timings were measured inside the approved Cargo release library test harness. The machine also had other regression work running, so wall times include system variation. The direct unsigned Windows CLI did not supply these samples.

| Runtime | Compile median | Tape initialization median | Frame median / P95 | Dispatches through exit | Retained bytes | Theoretical FPS |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Python conventional | 923.20 ms | 39.0 us | 5,750.11 / 11,418.84 ms | 34,325,975 | 29,192,026 | 0.17 |
| Python optimized | 2,997.76 ms | 18.8 us | 351.46 / 403.92 ms | 1,247,653 | 56,831,713 | 2.85 |
| BFVM release library | 48.14 ms | 9.7 us | 5.03 / 6.12 ms | 1,016,379 | 28,287,248 | 198.78 |

On this workload the library P95 is below 8.33 ms. A 30 FPS budget leaves about 27.21 ms after that P95 for other work. This is a first-frame CPU result. It does not measure terminal repaint, human input, or a real-time simulation schedule.

## First-frame profile of the original artifact

The original source count was 34,325,975 through exit, including 29,379,054 pointer moves (85.6%). The attributed observer samples totaled about 31 ms and omit its own bookkeeping. This run was collected separately from the wall-clock benchmark.

| Region | Source instructions | IR dispatches | Entries | Visited cells | Attributed ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Multiplication | 5,630,583 | 372,156 | 34 | 29 | 11.150 |
| Comparison | 1,731,446 | 271,093 | 102 | 29 | 8.717 |
| Division | 1,186,461 | 194,473 | 87 | 51 | 6.134 |
| Fixed arithmetic | 728,179 | 90,992 | 17 | 23 | 2.830 |
| Trigonometric lookup | 1,737,834 | 16,490 | 17 | 28 | 0.640 |
| Perpendicular projection | 1,973,989 | 14,383 | 17 | 44 | 0.572 |
| Frame composition | 7,487,803 | 14,648 | 1 | 808 | 0.531 |
| Indexed reads / writes | 3,106,531 | 14,815 | 109 | See note | 0.553 |
| DDA and initial gaps | 1,817,008 | 10,420 | 51 | See note | 0.345 |
| Ray surfaces and entities | 2,165,487 | 8,119 | 56 | 343 | 0.269 |
| Minimap | 5,612,637 | 4,655 | 1 | 1,330 | 0.142 |
| HUD | 261,054 | 2,425 | 1 | 95 | 0.073 |
| Event traversal | 62 | 16 | 1 | 55 | 0.001 |

Visited-cell counts for the two indexed regions were 497 and 1,091. DDA and initial-gap regions visited 123 and 25 respectively. These sets overlap. The first frame has no enemy scheduling or newly inserted combat events. The dedicated full-route profiler was itself blocked by Windows App Control locally, so no full-route region timing is claimed. This does not invalidate the independently executed runtime comparison.

The radix-16 variant grows from 6,035,272 to 6,035,708 bytes. It reduces source operations through the first completed frame from 33,459,096 to 27,878,952 (16.7%). The 256-direction rational oracle accepts both paths. Complete victory and defeat outputs and tapes matched in the Python optimized VM when comparing the baseline with the variant. The variant is opt-in so the same shipped artifact remains the basis of all three runtime comparisons above.

## Native campaign stage benchmarks

These are per-stage subsets of one matched in-process release run of each artifact, with identical input, output, final pointer, and tape. Stage 2 contains the pickups and door, and stage 3 is the boss arena.

| Stage | Frames | Original median / P95 / max | Radix-16 median / P95 / max |
| --- | ---: | ---: | ---: |
| Intro and enemies | 19 | 5.427 / 7.351 / 7.351 ms | 3.588 / 6.279 / 6.279 ms |
| Pickups and door | 28 | 5.218 / 8.837 / 9.030 ms | 4.268 / 5.800 / 6.128 ms |
| Boss arena | 28 | 5.365 / 6.775 / 7.569 ms | 4.469 / 5.823 / 5.917 ms |

Total measured execution time was 416.17 ms for the original victory and 312.47 ms for the radix-16 variant. Source instructions dropped from 2,648,623,767 to 2,192,935,569. The first-frame and campaign numbers exclude terminal repaint.

## Complete three-way equivalence

All 59 cases matched in output, final tape and final pointer in both Python references and the Rust release library harness. This includes 48 seeded bounded programs, the 256-direction corpus, idle and moving scenes, and both complete routes. The repository's 51-test Python suite passed again after the changes. Three Rust unit tests and eight Rust semantic integration tests passed. Formatting and Clippy passed. Direct CLI integration and one dedicated profile harness remain unverified on this machine because Windows denied their process launches. Hosted CI is configured but was not run.

| Workload | Python conventional wall | Python optimized wall | Rust library wall | Rust frame median / P95 / max |
| --- | ---: | ---: | ---: | ---: |
| Idle | 24.284 s | 1.453 s | 20.1 ms | 3.986 / 4.571 / 4.571 ms |
| Motion | 31.054 s | 2.115 s | 25.1 ms | 4.099 / 4.694 / 4.694 ms |
| Oblique angles | 39.137 s | 1.528 s | 30.5 ms | 3.763 / 4.139 / 4.139 ms |
| Victory | 349.547 s | 19.870 s | 317.8 ms | 4.303 / 5.435 / 6.411 ms |
| Defeat | 270.857 s | 10.796 s | 250.3 ms | 4.177 / 5.372 / 6.005 ms |

These are single matched route runs with scripted input. The stage benchmarks above come from a separate paired run of the original and radix-16 builds, so their absolute timings need not match the full-route row.

## Render validation and next milestone

See the [256-view and campaign benchmark](bfvm-native-validation.md) and the [v0.5.0 fixed-step design](bfengine-v0.5-design.md).
