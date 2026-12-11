# BFEngine v0.10.1 — Visual Evolution

Extract the complete inner ZIP, then open PowerShell in its extracted directory.

```powershell
Get-Content .\SHA256SUMS | ForEach-Object {
    $expected, $file = $_ -split '  ', 2
    if ((Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant() -ne $expected) {
        throw "SHA-256 mismatch for $file"
    }
}
& .\bfsdl.exe --hybrid --resolution 240x150 .\visual-evolution-hybrid.bf
& .\bfsdl.exe --combat-input .\visual-evolution-classic.bf
& .\bfsdl.exe --hybrid --resolution 240x150 .\visual-evolution-hybrid-campaign.bf
```

Run one launch command at a time. Hybrid and Classic launch the technical Sandbox. The third command starts the three-level campaign.

| Input | Action |
| --- | --- |
| WASD | Move |
| Mouse X or Q/E | Turn |
| Mouse Y | Look up and down in Hybrid |
| Left click or F | Attack |
| Right click held | Guard |
| R, 1/2/3 | Reload, select pistol/shotgun/melee |
| Space, left Ctrl | Jump, crouch |
| O | Interact |
| M | Toggle the Hybrid minimap |
| Esc, F11, X | Pause, fullscreen, exit |

Options include `--invert-y`, `--sensitivity-x`, `--sensitivity-y`, `--reduced-effects` and `--no-mouse`. SDL3 and the pixel resources are linked into the executable. See `NATIVE-LINKAGE.txt` and `licenses/DEPENDENCIES.txt` for dependencies. If Windows blocks execution, record its message and the executable SHA-256.
