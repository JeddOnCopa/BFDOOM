# ADR · Vertical firearm narrow phase

The existing horizontal center DDA yields the first enemy candidate and the distance to its occupied tile entry. Walls and closed doors still terminate the ray. Brainfuck checks a provisional vertical interval of 0 through 16 subunits for each enemy. For the crossing axis with quantized magnitude `speed`, it compares the scaled height `eye_height × speed ± abs(pitch_steps) × axis_distance × 8` against `0..16 × speed`. The comparison uses unsigned words and checks downward underflow before subtraction. Tile-entry depth avoids a second traversal and preserves the quantized horizontal rules.

At standing neutral pitch the eye is at 12 and the original hit corridor is preserved. Jump and crouch change the eye height. Neutral aim can pass over an enemy while airborne. All weapon damage, ammunition costs and cadence are unchanged. An enemy rejected by the vertical test consumes the shot corridor. The model does not search for another enemy farther along the ray.

Melee range and guard remain horizontal. Enemy contact damage uses the previous adjacency test. Walls and closed doors are full height.
