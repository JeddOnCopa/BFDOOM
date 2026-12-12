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
