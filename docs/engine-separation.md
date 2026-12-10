# BFDOOM 0.3.0 — Engine Separation

**Eight instructions. Zero remorse.**

BFEngine is the reusable engine. Chronicles of a Software War Criminal is the game in development. Eight Instructions Studios is the studio identity.

## Architecture

| Layer | Files | Responsibility |
| --- | --- | --- |
| BFEngine | `bfdoom/emitter.py`, `bfdoom/engine.py`, `bfdoom/events.py` | Tape layout, bounded scratch, arithmetic and language primitives, grid and map operations, occupancy, movement, ray traversal, view projection, damage directions, byte input, and bounded events |
| Game | `bfdoom/campaign.py`, `bfdoom/levels.py`, `bfdoom/classic.py` | Weapons, inventories, pickups, enemy policies, the campaign coordinator, outcome rules, and game-specific display |
| Runtime | `bfdoom/vm.py`, `bfdoom/__main__.py`, `bfdoom/source_trace.py` | Eight-bit execution, conventional dispatch, optimized dispatch, terminal byte I/O, and offline source-step tracing |
| Build | `bfdoom/build.py`, `bfdoom/config.py` | Configuration validation and deterministic assembly |

At runtime the terminal reads the artifact and calls the generic VM. The engine and game Python modules emit Brainfuck at build time. The conventional VM retains the original bytes and a bracket table and dispatches each source instruction. The optimizer additionally folds eligible loops and compresses runs. Both use the same wrapping byte contract.

The legacy modes `--map base` and `--map crossing` remain available. The base artifact still has SHA-256 `17579f608e97ee96541698d8399e56cb6e0614fad2fdd82075097b722dd4ce5d`. The independent `--map engine-demo` program owns a separate map and exit condition. Its navigation objective and two-entry event queue require no campaign rules or weapons.

## Configuration

`python -m bfdoom.build --config levels.json --output custom.bf` assembles a campaign. The root has a `levels` array. Each entry has `rows` (eight ASCII strings of eight characters), `spawn` (zero-based `[x, y]`), and `enemies` (zero to two `[kind, x, y]` entries). The build validates a solid perimeter, a single exit, the terrain alphabet, positions, non-overlap, and a key for any level with doors. The schema validates structure. Solvability and balance depend on the author.

```json
{
  "levels": [
    {
      "rows": [
        "########", "#......#", "#......#", "#...X..#",
        "#......#", "#......#", "#......#", "########"
      ],
      "spawn": [2, 3],
      "enemies": []
    }
  ]
}
```

This example wins with `ww`. The current engine uses 8 × 8 maps, up to two active enemies, cardinal headings, a 17 × 11 view and a discrete turn loop. Content files are consumed at build time. Larger maps, continuous time, mouse input, arbitrary rotation and networking remain outside this iteration.

## Damage, events, and discovery

Damage uses the attacker's position after its movement and the player's current heading. The largest absolute coordinate difference selects the axis. Equal diagonal magnitudes use the player's longitudinal axis, so a diagonal tie reports FRONT or BEHIND. Current enemy melee still requires cardinal adjacency. Each attack reports the number of hit points actually lost, including when fewer remain than the attack's nominal damage. Attacks are processed by entity slot in turn order. Fresh damage is red when ANSI is enabled and always has a textual direction, attacker and amount.

The game uses an eight-entry FIFO with five wrapping byte cells per entry. Each entry holds an event kind, attacker, lost HP, direction, and freshness. Inserting a ninth event evicts the oldest. The HUD presents fresh details oldest first and consumes their freshness bits. `Recent:` lists the retained event categories oldest first. Red overlays, damage details and boss-phase warnings only accompany fresh entries. The log survives level transitions.

The minimap starts with structural tiles and the player's position and heading. A ray reveals the first visible object it marks and any enemy it actually hits. Solid terrain occludes both. An uppercase enemy is currently visible. A lowercase enemy marks its last seen tile and never follows the enemy through obstacles. A confirmed kill removes the marker. Items remain mapped until collected. New levels clear discoveries. The aiming reticle and attack selection continue to share the central ray.

## Validation

`python -m unittest discover -v` runs the preserved 38 tests and six engine separation tests. The campaign uses the same winning and losing routes recorded in the [campaign report](campaign-report.md), including full transcript and tape equality across both VMs. Additional fixtures verify all headings and diagonal rules, simultaneous attacks and freshness, queue eviction, LOS discovery and memory, independent demo completion, deterministic configuration and invalid perimeter rejection.

The baseline rerun passed all 38 cases in 378.948 seconds before workspace changes. The final regression passed all 44 cases in 194.479 seconds on Windows 11 with Python 3.15.2. A focused rerun also verified that the central reticle reports the visible target and clears when the target leaves the view. A native Windows console run displayed a red frontal damage event with the correct attacker and one HP lost. Its campaign had SHA-256 `26168ed08af556be2ed9ed01b47e46b76c351bf6506ebbfc62707e75bb157969`.

```console
python benchmark.py --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --workload victory --rounds 3 --warmup 1 --profile
```

## Artifact and performance

The checked-in campaign is 3,399,292 bytes and contains 3,399,292 Brainfuck instructions. Its SHA-256 is `9164e9896c3c77d852fd7b68ffab07fa1ec112942a855eaf19a665d2f610436c`.

| Metric | Campaign baseline | v0.3.0 |
| --- | ---: | ---: |
| Source bytes | 3,488,588 | 3,399,292 |
| Stored optimized operations | 61,182 | 102,964 |
| Maximum tape cells touched on the winning route | 513 | 1,109 |
| Source operations through the first completed frame | 20,188,230 | 11,087,173 |
| Total source operations on the winning route | 1,233,672,722 | 654,764,685 |
| Optimized Python allocation peak | 14,531,693 B | 22,137,973 B |
| First completed frame, median / p95 | 7.459 / 10.316 ms | 7.158 / 8.023 ms |
| Full victory frame timing, median / p95 | 13.755 / 22.299 ms | 11.041 / 19.974 ms |
| Generation time, one first-workload sample | 57.188 ms | 139.048 ms |

Positioning scratch next to frequently used state shortened source pointer traversals. The tactical visibility maps grow the tape footprint and the new display and event paths grow the optimized instruction stream. The benchmark measures Python allocations during compilation and execution together, separately from timing. It does not measure OS working set.

Timing uses three measured rounds and one warmup on Windows 11 with Python 3.15.2. The v0.3.0 timings were repeated after the regression suite, without the profiling pass. The baseline full-route timing is from the earlier campaign report.
