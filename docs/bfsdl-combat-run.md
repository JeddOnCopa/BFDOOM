# Run BFEngine v0.9.1 Combat & Momentum

Extract the complete inner ZIP. Open PowerShell in the extracted directory.

```powershell
Get-Content .\SHA256SUMS | ForEach-Object {
    $expected, $file = $_ -split '  ', 2
    if ((Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant() -ne $expected) {
        throw "SHA-256 mismatch for $file"
    }
}
& .\bfsdl.exe --combat-input .\combat-momentum-medium.bf
```

SDL3 is linked statically. See `NATIVE-LINKAGE.txt` for Windows dependencies and `licenses/DEPENDENCIES.txt` for dependency notices. If the listed MSVC runtime is missing, use your normal process to install the official Microsoft x64 Visual C++ Redistributable. If Windows blocks the executable, record the message and the executable hash for review on an authorized machine.

| Input | Action |
| --- | --- |
| WASD | Move |
| Mouse or Q/E | Turn |
| Left click or F | Attack |
| Right click held | Guard |
| R | Reload |
| 1 / 2 / 3 | Pistol / shotgun / melee |
| Space | Jump |
| Left Ctrl held | Crouch |
| O | Open a keyed door |
| Esc / F11 / X | Pause / fullscreen / exit |

For physical acceptance, hold W while turning through several full revolutions and attacking. Try reloading, guarding, jumping, and crouching during play. Switch focus with inputs held, refocus, and resume with fresh input. Resize and toggle fullscreen to check centering and bounds. Use `--no-mouse` for keyboard movement, turning and attack.

```powershell
& .\bfsdl.exe --combat-input --seconds 60 .\combat-momentum-medium.bf
```

Save the exit summary and note the OS and display driver. Input timing covers event dequeue through presentation return. Hardware and display scanout are outside that measurement.
