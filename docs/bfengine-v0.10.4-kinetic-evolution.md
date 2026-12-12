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
