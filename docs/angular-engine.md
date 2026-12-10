# BFEngine v0.4.0 — The 360° Incident

## Baseline and reproducibility

The local restoration branch `restore/bfengine-v0.3.0` points to `4f7ee53534632738e19fecc81c5b9ca76a3c9b4f`. It captures the pre-existing tracked and untracked project files and was created with a temporary Git index. The actual index and working files were preserved. The baseline 44 tests passed in 198.477 seconds on Windows 11 with Python 3.15.2. The cardinal campaign remains available via `--map cardinal` and regenerates at SHA-256 `9164e9896c3c77d852fd7b68ffab07fa1ec112942a855eaf19a665d2f610436c`.

The new default artifact is 6,035,272 bytes, all Brainfuck instructions. Its SHA-256 is `4799ad278d8c89819f6cd77ffeabab8eb9659f13deb6a2bd7b2d4a7d9d4a664a`. Regenerate it with `python -m bfdoom.build`. Only the byte-oriented VM and terminal adapter run in Python during play. The generator, geometric oracle, and benchmarks are offline tools.

## Decisions

- **Coordinates.** An unsigned Q4.4 byte stores a coordinate in sixteenths of a tile. An 8 × 8 map occupies the lower half of the byte range and has a solid perimeter. The smaller representation reduces DDA work. For a future 32 × 32 map, widening coordinates and map indices is required.
- **Arithmetic.** The reusable library stores signed Q8.8 as two wrapping little-endian cells. It emits addition, subtraction, carry, borrow, unsigned and signed comparisons, conversion, and multiplication with truncation toward zero. Division by a nonzero compile-time byte returns quotient and remainder. The exposed word operations wrap modulo 65,536. The angular engine uses bounded unsigned products for DDA initialization rather than wrapping an out-of-range signed result.
- **Angles.** Zero is east. Positive angles go clockwise with map Y increasing south. A byte represents a full turn in steps of 1.40625°. Q/E change the value by eight. Brackets change it by one. Build-time sine and cosine constants have scale 64. Runtime selects the constants and computes ray crossings and motion in Brainfuck. The error from rounding each component is at most 0.5 in the scaled representation. The worst measured heading error across all 256 vectors is 0.545 degrees.
- **Motion and collision.** Movement is half a tile per action before quantization. Separate signed remainders preserve fractional motion between actions and prevent systematic speed drift. The player is a square with half-width 2/16 tile. Each axis tests the four corners of its proposed position against walls, doors, and live enemies, resolves X before Y, and clears that axis's remainder on rejection. The half-tile bound prevents an axis step from skipping a full solid tile. The other axis can still slide. Entering a new center tile triggers collection and the existing exit check. Door interaction uses the nearest cardinal face. Enemy movement and attack adjacency retain the campaign's tile rules.
- **Angular DDA.** Compare `dx * abs(vy)` against `dy * abs(vx)`, where dx and dy are current distances to the next boundaries. A crossing updates just its distance by 16. The residual changes by an exact multiple of 16, so the engine stores its high portion separately. A zero direction component disables crossings on that axis. At equal times X visits first, then Y if X was traversable. An origin on a boundary can enter a negative-side tile at distance zero. Rays stop at the first wall, closed door, exit, or living entity.
- **Projection.** A hit distance is compared at runtime with depth boundaries derived from the crossed-axis speed and the cosine of the ray's offset. Constants encode the threshold for each discrete band. Selecting the band in Brainfuck applies perpendicular-depth correction and avoids a render-time division by zero. The central ray supplies the shot target. Rendering stays at 17 × 11. The field of view defaults to 60° and accepts 20–110° at build time. Offsets snap to the nearest angle unit.
- **Damage.** Threat direction uses the attacker center minus the actual player coordinates projected onto the current angular forward/right basis. The greater absolute dot product determines FRONT/BEHIND or LEFT/RIGHT. Equal magnitudes favor the forward axis. Event order, health limits and freshness retain the v0.3.0 contract.

## Reproducible checks

```console
python -m unittest discover -v
python -m bfdoom.build --map angular-demo --output demo.bf
python -m bfdoom demo.bf
python benchmark.py --cardinal --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --workload first --rounds 3 --warmup 1 --profile
python benchmark.py --workload oblique --rounds 3 --warmup 1 --profile
python benchmark.py --workload victory --rounds 1 --warmup 0
```

The navigation demo displays the fractional coordinates and heading, reuses BFEngine's DDA and collision routines, and completes with `aawwwwwd`. It has no campaign state. Set `BFDOOM_FULL_ANGULAR_EQUIVALENCE=1` when running `tests.test_angular.AngularTests.test_complete_angular_campaign_routes` to add complete conventional VM runs and compare the output and final tape byte for byte. Those runs take several minutes. Winning and losing campaign routes are defined in [routes.py](../bfdoom/routes.py). Both reach level three and exercise pickups, the door, both weapons, reloads and carried inventory. The regression passed all 51 tests in 262.001 seconds. Focused reruns further checked complete projected columns, diagonal fractional carry, and subcell damage direction. The complete angular campaign produced identical output and final tapes in both VMs for both routes. The 75-frame victory transcript hashes to `4e03e2083c53efb5102b6cea0e3234c960d5d7ab2438fa883de4f11ec3d586e4` and the 60-frame defeat hashes to `52466e5ee7de75e27ab4246de5ad79418b38b3c2937d5ac4db160a30c79a5bba`. The angular test oracle sorts exact rational grid intersections independently of the engine's residual loop. Automated fixtures exercise all 256 headings, parallel rays, corner ties, correction, targeting, pickups and angular damage, and check the legacy programs separately.

## Future real-time input and mouse contract

The current reader consumes one ASCII action at a time and blocks. A future versioned binary profile can use the following fixed-length events. Zero terminates the stream at a packet boundary. Within a packet it is valid payload. The host must send complete packets because the byte VM represents EOF as zero.

| Opcode | Payload | Meaning |
| --- | --- | --- |
| `80` hex | 1 byte | Advance 1–255 simulation ticks. Zero is invalid. |
| `81` hex | 1 byte mask | Held forward, backward, left, right and sprint states |
| `82` hex | Signed little-endian 16-bit delta | Horizontal angle input in engine units |
| `83` hex | 1 byte mask | Held mouse buttons |
| `84` hex | 1 byte mask | Edge-triggered fire, reload, interact and weapon selection |

An adapter would translate operating-system events into bytes. Brainfuck would maintain held state, consume queued deltas in order, resolve collisions and actions on tick boundaries, and decide when to render. The packet profile, time source, and capture are design only.

A 30 FPS target allows 33.3 ms per frame. An initial budget is 20 ms for raycasting and projection, 5 ms for simulation, 5 ms for terminal output, and 3.3 ms for scheduling margin. The angular version remains turn-based. To approach the target, measure the division, DDA residual comparison and indexed lookups separately, then evaluate limb tables, occupancy locality, and reusable angular constants while retaining the exact-rational oracle.

## Recorded performance

Windows 11, Python 3.15.2. The first-frame and oblique workloads use three measured trials and one warmup. The victory timing is a single trial of 75 frames. First-frame and oblique wall times were repeated sequentially after the regression processes completed. The victory timing was collected while the regression ran. Source counts and output hashes are deterministic. Memory is peak Python allocations during optimized compile and run, separate from timing.

| Metric | Cardinal v0.3.0 | Angular v0.4.0 |
| --- | ---: | ---: |
| Artifact bytes / original instructions | 3,399,292 | 6,035,272 |
| Optimized operations stored | 102,964 | 253,068 |
| Peak visited tape cells | 1,109 | 1,330 |
| Peak Python allocations | 22,137,973 B | 50,739,233 B |
| First-frame source instructions | 11,087,173 | 33,459,096 |
| Compile median / P95 | 792.385 / 842.917 ms | 1,678.053 / 1,747.276 ms |
| First-frame median / P95 | 8.765 / 12.860 ms | 164.043 / 168.842 ms |
| Generation sample | 115.980 ms | 167.475 ms |

The oblique workload traverses headings 0, 8, 16 and 24 and holds heading 24 for four additional frames. Its per-frame source count ranged from 33,459,096 to 34,977,659, with median 154.143 ms and P95 174.695 ms across the measured trials. The angular victory workload measured 266.565 ms median and 365.952 ms P95. The corresponding cardinal comparison is the matched first-frame workload. Campaign timings involve different input sequences.

The main costs are runtime lookup dispatch, residual products and comparisons, and index traversal on the Brainfuck tape. The renderer emits one ray kernel and reuses it for all 17 columns. Precomputed projection boundaries replace per-ray division and general multiplication at the end of each cast. Current latency exceeds the 33.3 ms budget. A future optimization should prioritize reducing repeated full-width threshold probes and table pointer traversal, and benchmark those in isolation against the oracle.
