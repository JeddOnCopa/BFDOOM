# BFEngine v0.5.0 input protocol

Use binary stdin with the original eight Brainfuck instructions, zero-initialized wrapping 8-bit cells, bounded tape of at least 30,000 cells for the supported launch configuration, and EOF returning zero. Replay mode reads events without elapsed host time. Packet codes are specific to `realtime.bf`; the generic BFVM language and the turn-based `doom.bf` remain unchanged.

| Code | Payload | Behavior |
| --- | --- | --- |
| `00` | None | End replay or live session |
| `80` | Unsigned tick count | Execute up to 255 ticks, stopping on a game ending |
| `81` | Movement bitmask | Replace held W, S, A, D, Q, E in bits 0 through 5. Clearing a bit releases that key |
| `82` | Signed 16-bit LE horizontal delta | Rotate modulo 256 while unpaused using the configured multiplier |
| `83` | Buttons bitmask | Replace held primary fire in bit 0 |
| `84` | Action bitmask | Latch fire, reload, interact, pistol or shotgun in bits 0 through 4 for the next unpaused tick |
| `85` | None | Output a frame, beginning with FF (`0c`) and ending with RS (`1e`) |
| `86` | None | Toggle pause and discard pending actions |
| `87` | One byte | Zero for monochrome, nonzero for color |
| `88` | One byte | Zero for one heading unit per mouse count, nonzero for two |

All codes and bytes are hexadecimal in the table. Unknown opcodes are ignored. Writers must send complete packets. A zero byte within a payload is data. The raw Brainfuck artifact cannot distinguish a zero byte from an EOF injected mid-payload, so malformed truncated replays are outside the contract. The live adapter constructs and sends whole packets. Events are consumed in byte order. Repeated action edges before a tick coalesce per action. Simultaneous actions are serviced in a fixed priority. Reload and weapon selection can block a shot in the same tick. The high byte of a signed mouse delta is consumed and contributes zero modulo 256 with either multiplier.

## Decisions and limits

- The scheduler accumulates nanoseconds scaled by 60 and runs at most four ticks per pass. It reports wall-clock ticks discarded during sustained stalls. It never skips a Brainfuck update within an emitted packet. Input queued before a pass applies before that pass's due ticks. The live scheduler coalesces overdue render requests into one frame. For exact playback, save the resulting packet stream or construct the sequence directly.
- Movement uses Q4.4 position with fractional carry, a maximum axial step of one sixteenth of a tile per tick and a nominal open-floor speed of 3.75 tiles per second. The lookup normalizes diagonals. The existing four-corner, axis-separated collision checks retain wall sliding. Continuous Q/E moves one heading unit per tick.
- Pistol and shotgun cadence are 12 and 30 ticks. Reload completes after 45 and 60 ticks, respectively. Weapon switch completes after 15 ticks and retains any existing fire cooldown. Valid reloads transfer rounds at completion. Successful events and damage display for up to 120 unpaused ticks after the most recent event. The existing small event history shares this visibility timer.
- A Brainfuck update dispatches the existing enemy rules every 30 ticks. Sentries and tanks retain their patrol periods and the stalker its faster movement. THE COMPILER retains its two phases. The baseline always advances living enemies on the enemy clock, with no line-of-sight activation. Damage is restricted to orthogonal neighbors. This permits observation while out of adjacency, but nearby enemies act even if the player is idle or facing away. These timings are initial balance values verified against deterministic victory and defeat routes.
- Combat traces its own center ray when firing. Rendering updates the visual minimap discovery cache and displayed target, so raw tapes from different render schedules may differ in presentation cells while gameplay agrees. The three VMs still produce identical complete tape and output for identical packet streams.
- The Rust line adapter works with ordinary stdin without external libraries. It accepts `mouse -15`, `button down`, `button up` and `sensitivity 2` for injected events. Ordinary terminal input lacks a portable key-release stream and relative mouse capture. Physical WASD key-down/up and physical mouse capture remain pending. The ANSI alternate screen and cursor are restored on `quit`, EOF and Rust error unwinding. Abrupt termination, including the console's default Ctrl+C behavior, has no cleanup guarantee. Use `--raw` for redirected output or non-ANSI terminals. On both Windows and Linux, use an ANSI-compatible terminal tall enough for the HUD for live redraw.
