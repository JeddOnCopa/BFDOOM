# BFDOOM 0.1.0 test report

## Artifact

The checked-in `doom.bf` is 1,890,854 bytes and contains 1,890,854 Brainfuck instructions. Its SHA-256 matches the audited MVP.

```text
0a958ca68bc1ebaca21cb9d23d2bf3fd62cde5ccff1549b3cb9f9a2cefa1feb5
```

The release changes affect tests, documentation, and the benchmark. The shipped interpreter, generator, terminal adapter, and Brainfuck artifact were preserved. The geometric oracle is confined to `tests/`.

## Functional traceability

The release-candidate run of `python -m unittest discover -v` passed all 23 tests in 71.573 seconds on Windows 11 with Python 3.15.2.

| Behavior | Evidence |
| --- | --- |
| Wrapping cells, byte I/O, EOF, nested loops, bounds, and instruction budget | `VirtualMachineTests` |
| Indexed map access preserves values and can reuse its traversal cells | `EmitterTests.test_indexed_reads_preserve_values_and_trail` |
| Byte-for-byte regeneration and source restricted to the eight instructions | `test_artifact_is_reproducible_and_pure` |
| ASCII view and heading changes | `test_rendering_and_turns` |
| Geometric intersections and corner ties for both slope signs | `test_corner_ties_lateral_then_diagonal_for_both_signs` |
| Distance bands and projected heights | `test_distances_and_projected_heights` |
| Wall and exit occlusion, exposed enemies, asymmetric scenes at all headings | `test_obstacles_occlude_enemies_and_exit`, `test_asymmetric_obstacles_in_every_orientation` |
| Grid movement, wall and sentry collisions, patrol and damage | `test_wall_collision_and_reverse`, `test_strafing_and_enemy_collision`, `test_enemy_patrol_uses_turns` |
| Hit, miss, and ammunition floor | `test_shot_hit_miss_and_ammo_floor` |
| Exit with a surviving sentry | `test_exit_is_locked_until_enemies_are_defeated` asserts that `ffwwwwwdd` reaches the exit at zero-based (6, 4), with one sentry remaining, positive health, and no victory or defeat |
| Win and loss, including terminal transcript | `test_vm_equivalence_through_victory_and_defeat` compares every output byte in both VM modes across a 12-frame win and a 10-frame loss. `test_defeat` checks zero health. |
| Alternate map reaches victory | `test_alternate_map_is_playable` |
| Unassigned bytes, explicit quit, EOF, and raw process I/O | `test_ignores_unknown_bytes_and_exits_on_eof_or_x`, `test_cli_runs_artifact_via_byte_streams` |
| Interactive read, flush before key input, ANSI redraw, fallback, Windows key mapping | `TerminalTests`, plus the native Windows console check below |

The geometry reference intersects the ray with grid lines using rational coordinates and sorts crossings by exact time. It implements the observed lateral-first tie rule and projects each resulting hit into an expected column. Tests compare all 17 columns of the Brainfuck output in 17 controlled scenes, across four headings. Fixtures cover the available depth bands on the provided map size, including the two bands with a three-character height. Coverage is limited to the selected arrangements and tape states.

### Native interactive check

On Windows 11 with Python 3.15.2, the actual terminal session displayed the initial HUD before input. Sending `ffddffwwwww` without Enter produced an ANSI redraw, showed ammunition decreasing, reached `VICTORY`, and exited with status zero. The automated tests use simulated terminals for fallback and Windows extended keys. Native terminal verification was limited to the Windows console.

## Reproducible performance

Run the benchmark separately from tests to avoid CPU contention.

```console
python benchmark.py --workload victory --rounds 7 --warmup 1
python benchmark.py --workload first --rounds 3 --warmup 0
python benchmark.py --plain --workload first --rounds 3 --warmup 0
python benchmark.py --workload defeat --rounds 1 --warmup 0
```

The JSON result records VM mode, scenario, sample counts, artifact and output hashes, the environment, and timing statistics. Timing uses in-memory byte I/O. The first sample includes initialization and rendering through the first input request. Subsequent samples include the action, enemy turn, and next frame through the next input request or game exit. P95 uses nearest rank. The three-sample startup p95 therefore equals the maximum. Timings vary with the CPU and system load.

### Recorded samples

Windows 11 (build 26300), Python 3.15.2. The benchmarks ran sequentially after the suite completed.

| Workload | VM | Frames | Median compile (ms) | Median frame (ms) | P95 frame (ms) |
| --- | --- | ---: | ---: | ---: | ---: |
| Victory | Optimized | 84 | 1,653.616 | 16.832 | 48.333 |
| First frame | Optimized | 3 | 613.386 | 6.944 | 12.445 |
| First frame | Conventional | 3 | 4,305.349 | 6,233.191 | 6,270.143 |
| Defeat | Optimized | 10 | 653.422 | 8.375 | 20.997 |

The matched startup workload emitted SHA-256 `94a1c2a6efa63c24a8e22ae942d7cfc62c0146d5453c0918bbe24b74fac9fa2c` in both modes. The complete victory workload emitted SHA-256 `a6ddda1025dabf85840dd94225d922b5b5b4877ffa81ea3d5a94a5a093137370`. The defeat workload emitted `9d8fee2bc3f05659801fa50f3f8af673762a007e225887dbb3e1217f1713d4f8`.

See [Interpreter compatibility](compatibility.md) for the byte, tape, EOF, and display requirements.

## Release review

The available release tree was reviewed against its recorded creation and the checked-in generator. Python imports resolve to the standard library or local modules. The two maps, ASCII output, and gameplay code are defined in this project. The tree contains no DOOM source, graphics, music, or other assets from the original game. The release tree carries the [MIT License](../LICENSE) with the copyright notice for Eduardo Juarez, 2026. No Git history was available in the working directory.

The 22-file release inventory was checked for local paths and common credential patterns. A temporary Git repository verified that local Python caches, environments, editor settings, and the optional generated map are ignored, while the release files are visible. The artifact regenerated byte for byte from the copied source. Hosted GitHub Actions execution remains pending until a repository is configured.
