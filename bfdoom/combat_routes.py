"""Replays for the versioned Combat & Momentum byte protocol."""

from .expansion_routes import FIRST, VICTORY, reload_weapon
from .realtime_routes import action, shots, ticks, walk


def stance(mask):
    return bytes([137, mask])


MELEE = action(32) + ticks(16)
JUMP = action(64)
GUARD = stance(1)
CROUCH = stance(2)
RELEASE = stance(0)

# Round-trip aim rotates away from the first encounter for two intentional misses.
MISS_VICTORY = (
    bytes([130, 128, 0]) + shots(2, 12) + bytes([130, 128, 0])
    + ticks(11) + shots(4, 12) + reload_weapon(45) + shots(4, 12)
    + reload_weapon(45) + walk(1, 200) + VICTORY[len(FIRST):]
)
