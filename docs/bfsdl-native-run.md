# BFEngine v0.10.3 — Native Evolution

Extract the inner ZIP and open PowerShell in the extracted directory. The Windows x64 executable includes SDL3, the C runtime, and graphics resources. See `NATIVE-LINKAGE.txt` and `licenses/DEPENDENCIES.txt` for the Windows imports and dependency notices.

```powershell
Get-Content .\SHA256SUMS | ForEach-Object {
    $expected, $file = $_ -split '  ', 2
    if ((Get-FileHash -LiteralPath $file).Hash.ToLowerInvariant() -ne $expected) {
        throw "SHA-256 mismatch for $file"
    }
}

# Game Feel Lab
& .\bfsdl.exe --native --resolution 640x360 --fov 90 --rays 640 .\native-evolution-game-feel.bf
# Native Sandbox
& .\bfsdl.exe --native --resolution 320x200 --fov 90 --rays 320 .\native-evolution-sandbox.bf
# Native Campaign
& .\bfsdl.exe --native --resolution 320x200 --fov 90 --rays 320 .\native-evolution-campaign.bf
# Classic
& .\bfsdl.exe --combat-input .\perspective-scale-classic.bf
# Hybrid Legacy
& .\bfsdl.exe --hybrid --resolution 320x200 .\perspective-scale-hybrid-campaign.bf
```

Run one launch command at a time. Perspective Lab is also included as `native-evolution-lab.bf`.

| Input | Action |
| --- | --- |
| WASD | Move |
| Mouse X or Q/E | Turn |
| Mouse Y | Look up and down in Hybrid Legacy and Native |
| Left click or F | Attack |
| Right click held | Guard |
| R, 1/2/3 | Reload, select pistol/shotgun/melee |
| Space, left Ctrl | Jump, crouch |
| O | Interact |
| M | Toggle the graphical minimap |
| F6/F7 | Narrow/widen Native FOV |
| Esc, F11, X | Pause, fullscreen, exit |

Smaller silhouettes retain the existing Brainfuck hitboxes. Desktop input, latency and Game Feel require physical acceptance. If Windows blocks the executable, record its message and SHA-256.
