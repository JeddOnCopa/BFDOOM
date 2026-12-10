# Run BFEngine v0.6.1

Extract the complete archive into a folder and open a terminal there. It contains the native executable, `realtime.bf`, project and dependency licenses, the native linkage inventory and `SHA256SUMS`.

## Windows x64

Run on an authorized machine. Windows system DLLs come from the operating system. If the native linkage inventory lists the MSVC runtime and it is absent, use the official Microsoft x64 Visual C++ Redistributable through your normal software installation process.

```powershell
Get-FileHash .\realtime.bf, .\bfsdl.exe -Algorithm SHA256
& .\bfsdl.exe .\realtime.bf
```

Compare the reported hashes with `SHA256SUMS`.

## Linux x64

The binary requires a glibc environment compatible with the build runner and an installed graphical driver. It uses the host's display libraries and drivers. `NATIVE-LINKAGE.txt` lists the libraries resolved on the build runner. SDL3 is linked into the executable.

```bash
sha256sum -c SHA256SUMS
./bfsdl ./realtime.bf
```

## Manual acceptance

Hold **W/A/S/D** to move, aim with the mouse or **Q/E**, fire with left click or **F**, and reload with **R**. Turn through several full revolutions while holding W and firing. Switch focus while a movement key and the mouse button are held, then refocus and press **Esc**. Check that fresh inputs are required to resume movement and fire. Verify that Esc releases the mouse, resizing preserves the frame, F11 toggles fullscreen, and X or closing the window exits. Add `--no-mouse` to test the keyboard-only path.

For a 60-second graphical session run `bfsdl --seconds 60 realtime.bf` with the appropriate local executable path shown above. Move, aim and fire during the interval. Save the summary printed at exit and record the OS and display driver. Check `active_seconds` and `finished` to identify a campaign that ended early. The FPS denominator uses active time. The summary also reports ticks, discarded wall-clock ticks and retained VM bytes, plus timing distributions for Brainfuck updates and rendering, SDL presentation and input-to-present. Input timing measures event dequeue through the return from SDL presentation. It excludes hardware and display scanout latency.
