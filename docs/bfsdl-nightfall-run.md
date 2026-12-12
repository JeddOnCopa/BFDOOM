# BFEngine v0.10.4 Operation Nightfall

Run from the extracted package in PowerShell:

    & .\bfsdl.exe --native --resolution 320x200 --fps 60 .\kinetic-nightfall-rifle-lab.bf
    & .\bfsdl.exe --native --resolution 640x360 --fps 60 .\kinetic-spatial-continuous-campaign.bf

Use WASD to move, mouse to look, left mouse to fire, right mouse to guard,
left Alt to aim, left Shift to sprint, left Ctrl to crouch or slide, and
Space to jump. Use 1 for pistol, 2 for acquired shotgun, 3 for knife, and
4 for the experimental rifle in the lab. R reloads, O interacts, F8 toggles
hitboxes, M toggles the map, Escape pauses, F11 toggles fullscreen, and X exits.

Use --reduced-effects to reduce visual motion and lighting effects.
Use --weapon-vibration 0 to disable the optional weapon vibration.
The 120 FPS setting is experimental.

## Building and staging on Windows x64 MSVC

Use the existing Native Evolution workflow as the reference for the
bundled SDL3, static MSVC runtime and dependency inventory steps. Use this
checkout and generate the two Nightfall artifacts into build.

    python -m bfdoom.build --map kinetic-evolution --spatial-preview --scenario kinetic-lab --output build/kinetic-nightfall-rifle-lab.bf
    python -m bfdoom.build --map kinetic-evolution --spatial-preview --scenario campaign --output build/kinetic-spatial-continuous-campaign.bf
    cargo +stable build --release --locked --manifest-path bfsdl/Cargo.toml --target x86_64-pc-windows-msvc --bin bfsdl --message-format=json-render-diagnostics

Once the executable is copied to build/bfsdl.exe and the workflow steps
have produced the metadata, dependency tree and dumpbin output:

    python tools/package_bfsdl.py --nightfall --artifact build --binary build/bfsdl.exe --target x86_64-pc-windows-msvc --metadata metadata.json --dependencies dependencies.txt --linkage native-linkage.txt

Verify the ZIP hash and SHA256SUMS and launch both entries from the
extracted folder. The staged package includes the license inventory.

## Presentation profiles

- Retro Performance: --resolution 320x200 --fps 60. Recommended for acceptance.
- Retro Balanced: --resolution 640x360 --fps 60.
- Retro Enhanced: --resolution 960x540 --fps 60. Experimental.
- High Refresh: --resolution 320x200 --fps 120. Experimental.

In addition to the movement controls, Q/E turn without a mouse and F fires
a single input action. Use F6/F7 to decrease/increase horizontal FOV in
Native mode. Optional startup flags include --fov 90, --sensitivity-x and
--sensitivity-y, --invert-y, --no-mouse, --mono and --fullscreen.
