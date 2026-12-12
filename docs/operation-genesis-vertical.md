# Operation Genesis vertical audit

The original Native and Kinetic jump uses impulse 4, accumulated height
in sixteenths of a tile and gravity of one height unit per tick squared.
At 60 Hz the authoritative heights are 4, 7, 9, 10, 10, 9, 7, 4, 0.
Ground detection clears the airborne state as descent reaches zero.
The existing ceiling is a constant at 48 height units, with a standing
body height of 16 and a crouched body height of 9. It is independent of
the map terrain. The eye uses 12 units standing and 7 crouched, plus
altitude. The Native renderer blends stance transitions and consumes the
current jump height. Sprint stops when airborne and the slide timer is
cleared on the next update that observes an airborne player.

Use --jump-ms 450, 550 or 650 with --spatial-preview to build a distinct
artifact. Each option uses a deterministic constant-gravity parabola
sampled by the Brainfuck generator. A jump profile selects the tick
count and peak. The current candidates have 27, 33 and 39 ticks, each
peaking at 10 height units (0.625 tile). The compile-time parabola
z(t) = 4 H t (T - t) / T^2 implies initial velocity 4 H / T and
acceleration -8 H / T^2. BFVM publishes the rounded physical position
and switches from rising to falling at the midpoint. A second jump
request while airborne cannot restart the profile. Landing clears the
jump state on the exact final tick. The current profile peaks stay below
the original standing and crouched clearance limits.

The existing height field still quantizes to 1/16 tile. Higher precision,
a map-derived vertical collision model, general character locomotion
profiles and physical evaluation of landing and camera feel are pending.
No change to existing artifacts unless the option is selected.

    python -m bfdoom.build --map kinetic-evolution --scenario kinetic-lab --spatial-preview --jump-ms 550
