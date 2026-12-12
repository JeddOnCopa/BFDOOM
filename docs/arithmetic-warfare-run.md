# Arithmetic Warfare

Eight Instructions Studios  
Engineered differently. Naturally designed.

## Play the Genesis build

Extract the Windows package, then open PowerShell in the extracted folder.

    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\kinetic-nightfall-rifle-lab.bf
    & .\ArithmeticWarfare.exe --native --resolution 320x200 --fps 60 .\kinetic-spatial-continuous-campaign.bf

WASD moves. Use the mouse to look or Q/E to turn. Hold left Shift to sprint
and press C to crouch or begin a slide during a grounded sprint. Left Ctrl
is an alternate binding. Space jumps. Left click or F fires, right click aims with firearms or guards with the knife in the spatial profiles,
and left Alt remains an alternate ADS control. The archived Nightfall executable keeps its original guard binding. R reloads and O interacts. Keys 1 through 4 select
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

## Configurable gameplay bindings

Store overrides in a text file and launch with --bindings path/to/file.
Each line replaces one action mapping. Omit --bindings to restore defaults.

    forward=hold,up,w
    crouch=toggle,c,mouse:middle
    reload=edge,r

Physical names come from SDL key names, with mouse:left, mouse:right and
mouse:middle for buttons. Each action takes up to two bindings. To reuse
a default key, rebind its previous action in the same file. Conflicts and
keys reserved for display, pause or exit produce startup errors. Use edge
for fire, reload, interact, pistol, shotgun, knife, rifle and jump.
Continuous actions accept hold or toggle. Automatic-fire controls the
held-fire packet, while fire emits the discrete action packet. Pause and
focus loss clear held and toggled actions. The file is user-managed.

Use context=hold,mouse:right for the weapon-dependent action. It requests
ADS for firearms and Guard for the knife. A legacy file that explicitly
sets guard=hold,mouse:right retains that explicit binding unless context
is also specified. A binding without inputs, such as context=hold,
disables that action.
