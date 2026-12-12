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

## Remaining P0 work

Brainfuck still uses tile goals for AI adjacency and older collision rules, so those can differ temporarily from the host body. The Rust sweep currently covers static geometry and doors. Actor separation and contact with the player need to use physical positions. The current framebuffer shows the latest 60 Hz pose and retains transparent sprite art within the nominal impact volume. Subtick rendering, hitbox debug view and physical acceptance remain pending. There is no new performance benchmark or screenshot at this checkpoint. Sprint, Sprint-to-Fire, slide and Weapon Visual Fidelity remain pending.
