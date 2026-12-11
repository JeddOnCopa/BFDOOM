# Changelog

## 0.10.3 — Native Evolution preview

- Added a read-only BFN tape bridge and a native rectilinear DDA with depth-tested sprites.
- Kept Brainfuck authoritative for movement, combat and campaign progression.
- Added Game Feel Lab, a short Native jump and smaller pickups, enemies and door artwork.

## 0.10.2 — Perspective & Scale preview

- Added five rectilinear FOV profiles and a technical Perspective Lab.
- Projected walls and sprites from perpendicular depth, with near clipping and floor-anchored sprite heights.
- Preserved BFG v1, Classic, the three-level campaign and the existing physical and combat rules.

## 0.10.1 — Visual Evolution preview

- Added the BFG v1 display protocol, pixel materials, compact HUD and toggleable fixed-size minimap.
- Added bounded vertical mouse look and firearm elevation checks in Brainfuck, using the original horizontal DDA.
- Added independent Classic and Hybrid launch modes, technical scenarios, and the original three-level campaign in Hybrid.

## 0.10.0 — Beyond 256 preview

- Added rectangular, segmented map addressing and wider subcell coordinates and DDA distances.
- Added Boundary Lab, Extended Arena and an experimental 48 × 48 stress map.
- Preserved the v0.9.1 input protocol, combat rules and reproducible historical Brainfuck artifacts.

## 0.9.1 — Combat & Momentum

- Added ammunition caches and a standard Brainfuck melee weapon, frontal guard and integer vertical state.
- Added opt-in SDL combat input and weapon and stance cues.
- Preserved Expansion and deferred experimental sprint and slide.

## 0.9.0 — Expansion

- Added an optional 16 × 16 campaign candidate with three larger layouts and four enemy slots.
- Added deeper projection bands, floor and ceiling reference courses, and a compact large-map minimap emitter.
- Preserved the original Brainfuck artifacts, SDL protocol and gameplay constants.

## 0.8.0 — Immersion

- Added an optional Brainfuck renderer with first-person weapon masks, tick-driven effects and a compact HUD.
- Added scale-to-fit SDL presentation with uniform glyph proportions.
- Kept the campaign balance and existing Brainfuck artifacts and protocol. Updated benchmarks and the physical acceptance procedure.

## 0.7.0 — Glyph Geometry

- Added an optional Brainfuck renderer with 17 × 11, 25 × 15 and experimental 33 × 21 profiles.
- Added monochromatic door and sprite masks, distance-dependent scale, scene occlusion and wall shading.
- Preserved the original artifacts, campaign rules and frontend protocol.

## 0.6.1 — First Contact

- Prepared downloadable Windows and Linux SDL archives with locked dependency notices, linkage inventories and SHA-256 verification.
- Added a smoke test of the extracted package before artifact upload.
- Measured FPS over active gameplay and stopped counting discarded pulses after the game ends.

## 0.6.0 — Beyond the Terminal

- Added a separate SDL3 frontend for the original Brainfuck ASCII frames, with resize, fullscreen and relative mouse input.
- Added input and frame tests plus a Windows/Linux SDL build and smoke-test matrix.
- Preserved the terminal frontend, Python references and both Brainfuck artifacts. Physical SDL validation is pending.

## 0.5.2 — Breaking the Chains

- Selected Windows MSVC and Linux GNU explicitly in CI and retained locked toolchain evidence.
- Extended the sustained PTY check to send input while measuring frame delivery.
- Documented the GNU linker diagnosis, authorized build commands and dedicated-window relative mouse design. Physical acceptance is pending.

## 0.5.1 — Human Interface

- Added native terminal key press and release handling, simultaneous held controls, Escape pause and automatic pause on focus loss.
- Added experimental mouse aim from terminal columns, left-click firing, configurable sensitivity and a keyboard-only option.
- Added size-aware terminal presentation, Ctrl+C cleanup and restoration of Windows console modes.
- Kept the existing line-input fallback and both Brainfuck artifacts byte identical. Added synthetic native-event, resize and terminal cleanup tests.

## 0.5.0 preview — The Real-Time Disaster

- Added a fixed-step Brainfuck campaign with held movement, diagonal normalization, wall sliding, pause and independent render requests.
- Added firing, reload, weapon switch and enemy timing while retaining the three campaign maps and inventory.
- Added a BFVM clock, asynchronous line input and buffered terminal presentation, plus deterministic binary replays for both Python VMs and Rust.
- Preserved the byte-identical turn-based artifact. Physical key and mouse capture and real-terminal performance validation are pending.

## 0.4.1 — Performance Strike Back

- Added BFVM, a safe, generic Rust Brainfuck compiler and runtime with buffered byte I/O and resumable execution.
- Folded straight-line edits, odd-delta linear loops, and pointer scans while preserving tape bounds and EOF semantics.
- Added three-way output, tape and pointer comparisons, release benchmarking, and Windows and Linux CI.
- Added an optional radix-16 residue path for the angular DDA and kept the original default artifact reproducible.
- Recorded the Windows application control diagnosis and kept native library evidence separate from CLI launch results.

## 0.4.0 — The 360° Incident

- Added 256 wrapped headings, Q4.4 positions, normalized motion with fractional carry, and axis-separated collision sliding.
- Added angular DDA, configurable field of view, perpendicular projection, and directional damage in the view basis.
- Added a fixed-point arithmetic library, an angular visualization demo, and an exact-rational test oracle.
- Preserved the cardinal campaign and classic maps as explicit build modes.
- Documented an input contract for future ticks and mouse events and measured the angular cost against the cardinal baseline.

## 0.3.0 ? Engine Separation

- Separated reusable grid, raycasting, event, and tape emitters from campaign rules and packaged an independent navigation demo.
- Added validated JSON level configurations and preserved the classic v0.2.0 builds.
- Added directional damage, per-attacker damage events, a bounded history, and urgent health and reload cues.
- Updated the tactical minimap to show objects and enemies after ray discovery, with lowercase last-known positions.
- Reduced conventional VM memory by storing source bytes and bracket targets while stepping through every original instruction.

### Campaign carried into 0.3.0

- Added a three-level campaign with carryover health and inventory.
- Added the shotgun and separate ammunition pools, level keys and doors, and one-use pickups.
- Added stalkers, tanks, and THE COMPILER, a two-phase final boss.
- Added an aiming reticle, weapon art, a minimap, optional ANSI colors, and final statistics.
- Added full campaign VM equivalence tests, an expanded geometric oracle, and source-level benchmark counters.
- Preserved the v0.2.0 single-map generators and regression tests.

## 0.2.0

- Added a six-round pistol magazine and a separate 12-round starting reserve.
- Press R to top up the magazine from available reserve. A successful reload gives the sentries a turn.
- Added a one-time six-round pickup marked A to both maps, separate HUD counters, and status messages for reloading and empty ammunition.
- Updated the victory and defeat routes and added regression coverage for ammunition limits, conservation, partial reloads, pickups, and enemy actions during reload.

## 0.1.0 — Crimes Against Software Engineering Edition

- Initial playable BFDOOM MVP with two maps, an ASCII first-person view, and turn-based Brainfuck gameplay.
- Added an exact-rational geometry oracle and fixtures for corner ties, depth bands, projected heights, obstacles, and all four headings.
- Corrected the exit regression test to assert that a living player reaches the exit tile with a sentry still alive.
- Compared complete winning and losing transcripts in the optimized and conventional VMs.
- Added terminal adapter checks for key reads, frame flushing, ANSI redraws, and fallback output.
- Added benchmark workload selection, warmups, environment metadata, and output fingerprints.
- Documented interpreter compatibility and release test evidence. The playable Brainfuck artifact has the same bytes as the audited MVP.
- Added the MIT license and a GitHub Actions test matrix for Windows and Linux.
