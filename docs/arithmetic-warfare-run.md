# Arithmetic Warfare

Eight Instructions Studios  
Engineered differently. Naturally designed.

## Play the Genesis build

Extract the Windows package, then open PowerShell in the extracted folder.

    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\kinetic-nightfall-rifle-lab.bf
    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\kinetic-spatial-continuous-campaign.bf

WASD moves. Use the mouse to look or Q/E to turn. Hold left Shift to sprint
and press C to crouch or begin a slide during a grounded sprint. Left Ctrl
is an alternate binding. Space jumps. Left click or F fires, right click
guards, and left Alt aims. R reloads and O interacts. Keys 1 through 4 select
the pistol, shotgun, knife and experimental lab rifle. M toggles the map,
F8 toggles hitboxes, F6/F7 adjust FOV, Esc pauses, F11 toggles fullscreen,
and X exits.

## Build and prepare a local package

Build with the validated Nightfall MSVC and static SDL toolchain setup.
Select the new target explicitly and copy the reported binary to build.

    cargo +stable build --release --locked --manifest-path bfsdl/Cargo.toml --target x86_64-pc-windows-msvc --bin ArithmeticWarfare
    python tools/package_bfsdl.py --genesis --artifact build --binary build/ArithmeticWarfare.exe --target x86_64-pc-windows-msvc --metadata metadata.json --dependencies dependencies.txt --linkage native-linkage.txt

The Genesis packager checks the two Nightfall fixture hashes and uses the
same licensing, linkage and SHA-256 manifest checks as the previous package.
The historical workflow and artifact names are retained for reproducibility.
