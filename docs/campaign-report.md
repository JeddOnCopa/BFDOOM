# Campaign validation and performance

## Reproducible routes

Each character is one input byte. Both routes start at the beginning of the campaign and end in the final arena.

| Outcome | Input |
| --- | --- |
| Victory, 49 frames | `ffddffrwwwwwawdo2ff1wwaffwawaadd2rffrffwwwwaaw` |
| Defeat, 40 frames | `ffddffrwwwwwawdo2ff1wwaffwawwwww.............` |

The full regression passed all 38 tests in 510.924 seconds on Windows 11 with Python 3.15.2. The strengthened door, transition, and phase assertions also passed in a focused rerun. Run `python -m unittest discover -v` from the repository root. Sample the routes through the interpreter with `python benchmark.py --workload victory` and `python benchmark.py --workload defeat`.

The 28 v0.2.0 tests passed before development. The existing game tests now generate the classic artifact explicitly and the raw CLI test opens that generated script in a temporary directory. They still exercise the same behaviors and check the exact v0.2.0 hash. The artifact test also verifies that the checked-in campaign is reproducible. The classic geometry tests continue to check the shared coordinate and projection implementation.

| Requirement | Evidence |
| --- | --- |
| Unavailable weapons, valid switching, door locks and successful opening | `test_door_and_inventory` checks the turn counter, collision and target state |
| Shotgun damage, separate ammunition, switching to equipped weapon | `test_shotgun_damage_pistol_independence_and_ammo_types` contrasts the pistol and shotgun counters and checks a partial reload |
| Health, pickup consumption, and reserve limits | `test_bounds_and_full_health_medkit` tests saturation at 99, a full-health medkit that remains on its tile, and removal of collected ammunition |
| Stalker movement, doors, entity conflicts and tank cadence | `test_enemy_cadence_and_solid_occupancy` checks addresses in controlled levels |
| New entity glyphs and door occlusion | `test_oracle_for_doors_stalkers_tanks_and_boss` compares every view column against the exact-rational oracle |
| Phase threshold, boss bar and one-time warning | `test_boss_phase_threshold_and_warning` checks 9 HP versus 6 HP and the first transition |
| Per-level reset and persistent inventory | `test_transitions_reset_level_objects_and_keep_weapon_state` checks health, ammo, acquired weapon, key reset, boss setup and healing |
| Locked final exit | `test_final_exit_does_not_finish_with_boss_alive` reaches the exact exit with a living boss |
| Optional color and turn preservation | `test_color_toggle_is_raw_and_does_not_advance_turn` checks ANSI bytes and the unchanged turn count |
| End-to-end play in both VM modes | `test_full_campaign_equivalence` compares complete transcripts and final tapes for the winning and losing routes |

## Brainfuck artifact

The campaign source has **3,488,588 instructions in 3,488,588 bytes**, with SHA-256 `26168ed08af556be2ed9ed01b47e46b76c351bf6506ebbfc62707e75bb157969`. `python -m bfdoom.build` emits it deterministically. The normal runner loads only the artifact and the generic VM. The generator, independent oracle, and profiler are separate from play.

## Benchmark protocol

```console
python benchmark.py --classic --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --workload victory --rounds 3 --warmup 1 --profile
python benchmark.py --workload defeat --rounds 3 --warmup 1 --profile
```

Wall timing measures intervals between completed frames, from the previous controls line to the next one. The first frame includes initialization. Time between regular frames includes commands and enemy actions. Level transitions can produce a frame without an intervening input request. These timings exclude terminal repaint and human input. The optional source trace counts each original Brainfuck instruction, including pointer movements, using the same frame boundary. It groups runs only in its implementation and checks its output hash against the VM. Python peak memory is the compile-and-run allocation peak measured by `tracemalloc`, separate from the timed trials. Visited tape addresses are reported independently.

The active 64-tile map is reused across all three levels. The campaign adds entity dispatch, a minimap, messages and transitions, increasing source size and compiler memory. Its raycasting hot path skips terrain classification on empty cells and enemy dispatch when there is no occupant. This removes work without changing the geometry.

## Recorded results

Windows 11, Python 3.15.2. Timing samples used three trials and one warmup. Wall timings and generation times were measured again after the regression suite finished. Source traces and allocation profiles came from separate runs. Instruction counts and output hashes are deterministic.

| Metric | v0.2.0 base | Campaign |
| --- | ---: | ---: |
| Artifact bytes and source instructions | 2,061,968 | 3,488,588 |
| Optimized operations stored | 36,625 | 61,182 |
| Maximum tape cells touched in measured routes | 490 | 513 |
| Source instructions through first completed frame | 15,934,080 | 20,188,230 |
| First frame median / P95 | 5.912 / 8.073 ms | 11.616 / 12.644 ms |
| Generation time, one sample | 26.109 ms | 94.541 ms |
| Peak Python allocations, compile plus run | 8,401,193 bytes | 14,531,693 bytes |

| Workload | Source steps, min / median / max per frame | Total source steps | Median / P95 |
| --- | --- | ---: | ---: |
| v0.2.0 victory | 15,853,592 / 22,220,889 / 26,445,290 | 272,279,474 | 15.952 / 30.556 ms |
| v0.2.0 defeat | 15,934,080 / 19,494,600 / 25,160,977 | 221,263,169 | 8.719 / 20.484 ms |
| Campaign victory | 18,907,150 / 24,175,723 / 34,213,432 | 1,233,672,722 | 13.755 / 22.299 ms |
| Campaign defeat | 19,640,749 / 25,986,931 / 34,213,432 | 1,054,405,693 | 12.387 / 20.200 ms |

The full-route workloads have different layouts and lengths. The first-frame comparison uses the same starting layout. The campaign source is about 69% larger and executes about 27% more source operations through the first completed frame. Additional dispatch and display work contribute to that increase. Skipping the empty-cell and empty-occupant branches reduced the campaign's original startup run from 25,326,804 to 23,790,331 total source steps through quit, with the same output hash. Full conventional play remains intentionally much slower than the optimized mode.

A native Windows console run with ANSI enabled reached the victory screen. The final statistics read 46 turns, 12 shots and 5 kills. The supplied VM completed that route with a 513-cell tape and raised a bounds error with 512 cells. Hosted CI was outside this local run.
