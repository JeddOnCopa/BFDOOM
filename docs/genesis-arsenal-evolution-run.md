# Arithmetic Warfare — Arsenal Evolution Preview

Unzip the entire package before starting the game. Open `ArithmeticWarfare.exe` to reach the main menu. The launcher finds the Brainfuck scenarios and optional `bindings.example.txt` beside the executable.

Use Up and Down to move, Enter or Space to select, and Escape to go back. Click a menu option with the mouse to select it. Play includes the validated Nightfall campaign and three experimental Genesis Labs. Settings offers resolution, frame limit, reduced effects and a choice of layered or experimental volumetric weapon models in compatible Genesis Labs and Nightfall. Changes apply to the next session. The initial profiles are 320 × 200 and 60 FPS. 960 × 540 and 120 FPS are experimental.

Escape opens the pause menu. Restart, Main Menu and Exit ask for confirmation. Closing the window exits immediately. The X shortcut remains available when running a scenario from the command line.

Windows preferences are stored in `%LOCALAPPDATA%\ArithmeticWarfare\preferences.txt`. Restore defaults from Settings. The format contains five space-separated fields for schema version, resolution index, frame-limit index and the two boolean options. Schema 1 maps the resolution indices to 320 × 200, 640 × 360 and 960 × 540, and the frame indices to 60, 30 and 120. Invalid files fall back to defaults.

## CLI and gameplay controls

```powershell
& .\ArithmeticWarfare.exe --native --resolution 640x360 --fps 60 .\genesis-lab-550.bf
& .\ArithmeticWarfare.exe --native --layered-viewmodel .\genesis-lab-450.bf
& .\ArithmeticWarfare.exe --native .\genesis-lab-650.bf
& .\ArithmeticWarfare.exe --native .\kinetic-spatial-continuous-campaign.bf
```

See the controls and developer options in the First Look run guide in the source repository. W/A/S/D move, mouse looks, Shift sprints, C crouches or slides in the Genesis Labs, Space jumps, left click fires, R reloads and O interacts. Right click aims with a firearm or guards with the knife in Genesis Labs. Left Alt is the alternate ADS binding. Use 1–4 to select available weapons.
