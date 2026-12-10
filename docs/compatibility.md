# Brainfuck interpreter compatibility

`doom.bf` contains only `><+-.,[]`. The v0.4.0 campaign uses tape indices 0–1329. Provide at least 1,330 cells. Both the pointer and the tape contents must start at zero. Cell arithmetic must wrap modulo 256, including underflow. The supplied VM reserves 30,000 cells. Wider cells or saturating arithmetic change program behavior.

| Interface | Requirement or behavior |
| --- | --- |
| Input | Each `,` reads one byte. Use lowercase ASCII commands. Line-buffered front ends may require Enter. Unassigned bytes, including CR and LF, are ignored by the game. |
| Explicit exit | Send ASCII `x`. This works independently of the interpreter's EOF behavior. |
| EOF | The supplied VM stores zero, which quits. Interpreters that store 255 or preserve the previous cell can continue reading or repeat the last action. |
| Output | Each `.` emits one byte. The campaign starts in monochrome. The `v` command toggles ANSI SGR bytes without consuming a turn. Form feed (12) precedes each frame, and line feed (10) ends each line. The final outcome is plain ASCII. |
| Display | The supplied runner translates form feed into ANSI home-and-clear when supported and uses a newline fallback otherwise. Third-party runtimes can retain, display, or interpret form feed according to their own terminal conventions. |
| Raw streams | `python -m bfdoom --raw` preserves frame bytes. Redirected streams also use the raw byte protocol. |

Validation covers the two modes of the supplied VM and the release test fixtures. The v0.1.0 audit also compared that release artifact with an independent interpreter on selected routes. Compatibility depends on the contract above. No compatibility claim is made for a specific third-party distribution or terminal emulator.
