# BFEngine v0.10.4 Kinetic Evolution

## Spatial campaign preview

The optional Kinetic campaign now services a BFS v1 spatial step at the start of every unpaused simulation tick. Brainfuck supplies actor slots, health, level, door state and tile goals. Rust advances each live actor toward its goal by at most 18 subunits per axis per tick. The swept body uses 256 subunits per tile and checks the live map, including closed doors. Level changes clear the spatial slots. Dead actors are excluded from firearm queries and their final position can still render the death effect.

The CPU renderer and firearm query share the current Rust pose and the nominal width and height of the actor. Rendering does not advance simulation. Yaw and pitch remain immediate. Legacy artifacts retain their existing behavior. There are no new dependencies.

## Verification

The headless integration harness ran the generated preview through the full victory and defeat recordings at two presentation cadences. It compared final output, tape, pointer, firearm replies and poses at each tick. Both recordings contain actor movement away from tile centers. This exercises BFVM and the production geometry and rasterizer. SDL presentation and physical controls require a separate MSVC validation.

## Reproduce

From the feature worktree, with an authorized Windows MSVC toolchain and SDL prerequisites:

    python -m bfdoom.build --map kinetic-evolution --scenario campaign --spatial-preview --output build/kinetic-spatial-continuous-campaign.bf
    cargo run --release --locked --manifest-path bfsdl/Cargo.toml -- --native --fps 60 build/kinetic-spatial-continuous-campaign.bf

See the base project's Native controls. The preview leaves crouch, jump, weapons and inventory on their existing bindings.

## Contact, hitboxes and sprint

In the experimental profile Rust checks the proposed player footprint against the map and live actors. Enemy sweeps check the same footprints and reject overlap with the player and other live actors. AI melee proximity uses the physical enemy pose, a one-tile radial reach and a line-of-sight check. Rust reports the attack direction for the guard; Brainfuck reduces health.

Firearm hitboxes approximate the silhouette with three axis-aligned volumes. Lower body, torso and head use 70%, 84% and 46% of the nominal width. The lower volume covers both legs to tolerate animation. This keeps collision cost constant and rejects shots beside the head and above the silhouette. Oblique views and the gap between the legs remain approximations. Player melee retains the earlier ray test.

Left Shift + W enables sprint when grounded, standing and unguarded. Walking uses a fixed-point divisor of 64 and sprint uses 43, roughly 149% walking speed. Sprint cancels on crouch, airborne state, guard, W release or reverse input. Brainfuck blocks firearm and melee attacks while sprinting and for 9 simulation ticks after a pistol sprint, 17 for shotgun. Knife recovery is 9 experimental ticks. The release does not yet animate a one-arm pose. Recovery times require physical acceptance.

The focused automated replay verifies speed, ammunition conservation and absence of a firearm geometry request during the sprint and recovery windows. Victory and defeat recordings still match at two render cadences with the new contact rules. The headless library tests cover the simplified silhouette and exact footprint boundary.

## Remaining checks and features

Debug hitbox presentation, player melee migration, MSVC validation, performance measurements and physical acceptance remain pending. Sprint animation, slide, Weapon Visual Fidelity, recoil, vibration, ADS and the automatic rifle remain pending. Brainfuck still retains target tiles and historical AI scheduling.

## Motion and weapon presentation preview

The knife now uses BFS v1 opcode 07, a half-tile spatial query through the
same obstacle and silhouette volumes as firearms. Brainfuck retains its
damage and cooldown. F8 toggles world-space hitbox outlines in the spatial
preview. The outlines use the actual stepped volumes and are occluded by
nearer walls.

Hold left Shift and W to sprint. Press left Control during a grounded sprint
to enter the 13-tick slide. Keep a movement key held to apply its impulse.
The experimental slide has two speed tiers and stops accelerating at the
normal collision boundary. It uses a distinct rotated arm pose and optional
pixel streaks. Weapon recovery uses BFVM ticks and the visual pose follows
the same state. The preview includes a white tapered knife blade with a dark
handle, tick-driven weapon bob, a colored muzzle flash and a brief local
highlight on the hand and weapon with visual kick. Reduced effects disables
the flash, highlights, kick and streaks.

The slide does not yet retain momentum without held movement or implement
continuous deceleration. Weapon sway from mouse motion, configurable
vibration, ADS, rifle and a dedicated Kinetic Lab are pending. Headless
replays validate sprint, recovery, slide and both campaign endings. Windowed
SDL3/MSVC compilation, visual acceptance and performance measurement remain
pending.

## Operation Nightfall

Baseline d0ac72d. The spatial preview now provides bounded horizontal and
vertical mouse sway with elapsed-time decay and resets it on pause and focus
changes. Weapon vibration is cosmetic, follows the authorized shot tick
and accepts --weapon-vibration 0 through 1, with 0.40 by default. Reduced
effects suppresses both. Reload and switch lower the weapon on curves
based on their Brainfuck timers. The slide has its own tilt.

Hold left Alt to aim. Right click still guards. ADS uses the simulation
stance and stays blocked during sprint recovery. ADS slows walking to
approximately two-thirds before crouch scaling, narrows the FOV by up to
12 degrees (minimum 60), reduces mouse sensitivity by up to 35% and lifts
the weapon sight toward the center. The center ray continues to use the
current aim. The FOV and sensitivity transition are presentation effects.

Generate the 20 x 16 lab with:

    python -m bfdoom.build --map kinetic-evolution --spatial-preview --scenario kinetic-lab --output build/kinetic-nightfall-lab.bf
    cargo run --release --locked --manifest-path bfsdl/Cargo.toml -- --native --fps 60 --weapon-vibration 0.40 build/kinetic-nightfall-lab.bf

Headless evidence: the 320 x 200, 320-ray lab run rendered 120 frames and
produced an ADS capture. Measured processing P50/P95/max was
2.175/4.412/7.962 ms, with 36,676,160 retained VM bytes. This unpaced run
does not measure SDL presentation, refresh rate or physical input latency.
The motion tests and the full campaign replays passed, and the focused
integration checks ADS speed and its interaction with sprint.

The automatic rifle, complementary effects, full regression, sustained
performance run, capture sequences and Windows MSVC candidate remain
pending. No new dependencies or external publication.

## Nightfall rifle lab and candidate preparation

Press 4 in the lab and hold the left mouse button for automatic fire. The
laboratory rifle has a 30-round magazine, 60 reserve rounds and an interval
of six simulation ticks (600 rounds per minute at 60 Hz). Brainfuck owns
ammo, damage, cooldown and the 54-tick reload. The lab uses the extended
BFN v2 descriptor to publish separate rifle ammo. Campaign and historical
artifacts retain their previous weapon sets and BFN v1 contract.

Rust uses an eight-shot lateral spread pattern and a saturating vertical
recoil accumulator, driven by authorized shot requests and simulation ticks.
ADS halves those offsets. The longer barrel, side magazine, green sight,
brief flash and moving brass-colored pixel distinguish it visually. The
brass effect is procedural and allocates no particle buffer. ADS remains
left Alt and guard remains right mouse.

The new lab passed cadence, recoil-decay and partial-reload integration
checks. The historical and experimental campaign replays pass with two
presentation cadences. Eight historical hashes were regenerated and match.

| Lab profile | Frames | P50 ms | P95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: |
| 320 x 200, 320 rays | 120 | 0.498 | 0.566 | 0.711 |
| 640 x 360, 640 rays | 120 | 1.955 | 3.951 | 21.528 |
| 320 x 200, paced | 3602 | 1.550 | 2.378 | 78.261 |

These are headless processing timings with the rifle selected and ADS
active, outside sustained firefights. The paced test ran for 60.020
seconds with 18 late deadlines and 36,750,848 retained VM bytes. The
maximum and late deadlines remain relevant even though P95 fits the
16.67 ms budget. P99 and physical FPS were not measured. Engine captures
in the local build directory show the lab with ADS and the rifle flash.

The dispatch-only nightfall.yml workflow and package_bfsdl.py --nightfall
prepare a Windows x64 MSVC candidate. The host has no discovered MSVC
C++ toolchain and the workflow has not been published or run. See
bfsdl-nightfall-run.md for the package controls and exact commands.

## Operation Nightfall Resurrection

Recovered b48dc06 with a clean worktree and index and verified the bundle.
The interrupted session's Python process finished with exit code 0. Its
log reports 108 passing tests. The generator and artifacts are unchanged
in Resurrection, so the recovered run covers the same gameplay. The
reported wall time includes the interrupted session. The 32 BFSDL library
tests and 32 headless harness tests passed again. The rifle fixture now
fires to exhaustion, verifies no dry-fire recoil, and reloads 30 rounds
from the remaining reserve. Eight historical hashes match the saved
Nightfall validation.

| Profile | Frames | Average headless throughput | P50 ms | P95 ms | P99 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Retro Performance 320 x 200 | 240 | 1333.27 | 0.630 | 1.176 | 1.395 | 1.420 |
| Retro Balanced 640 x 360 | 240 | 451.60 | 1.904 | 3.628 | 4.127 | 5.253 |
| Retro Enhanced 960 x 540 | 240 | 234.71 | 3.806 | 6.368 | 7.463 | 10.569 |
| Retro Performance paced at 60 Hz | 3602 | 60.01 | 1.742 | 2.506 | 7.356 | 38.034 |

The paced repeat completed in 60.021 seconds and recorded 37 deadlines
at least one period late. P95/P99/max start delay was 1.933/16.747/99.935
ms. The maximum processing time improved from 78.261 to 38.034 ms while
the number of late starts increased from 18 to 37. This separates spikes
in frame processing from late starts and catch-up in the headless loop.
The data is insufficient to attribute individual stalls to an OS component
or to SDL. The harness renders every scheduled frame and advances every
scripted tick. Its late counts are therefore distinct from dropped SDL
frames and ticks.

Paced P95 simulation including hosted spatial calls was 0.175 ms, with
snapshot 0.008 ms, raycasting 0.102 ms and rasterization 2.288 ms.
Retained VM memory was 36,750,848 bytes. There are no separate BFS call,
texture upload, SDL presentation, working-set or physical latency
measurements for this run. Use 320 x 200 at 60 FPS for first acceptance.
960 x 540 and 120 FPS are experimental.

Captured ten headless frames using real BFVM and the CPU renderer. The
capture directory in the project root build/nightfall-resurrection contains
PPMs, PNGs, exact replay bytes and benchmark logs.

Local Windows build reached the locked dependency cache, then failed with
E0463 for missing x86_64-pc-windows-msvc standard libraries. Visual Studio's
vswhere returned no C++ toolchain. The complete BFVM GNU Cargo test also
stopped because dlltool.exe is unavailable. The authorized CI runner can
compile and run both suites without changing this machine. The dispatch-only
Nightfall workflow remains local. There is no executable ZIP or physical
acceptance yet. Known limitations include approximate silhouette volumes,
slide direction requiring held movement, and unfinished accessibility and
visual acceptance.
