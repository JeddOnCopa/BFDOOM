"""Deterministic byte recordings for the technical maps."""

from .combat_routes import CROUCH, JUMP, RELEASE
from .realtime_routes import action, shots, ticks, walk

BOUNDARY_APPROACH = bytes([130, 64, 0]) + CROUCH + JUMP + walk(1, 100)
BOUNDARY_DOOR = BOUNDARY_APPROACH + RELEASE + action(4) + ticks(1)
BOUNDARY_VICTORY = BOUNDARY_DOOR + shots(2, 12) + walk(1, 80)

ARENA_VICTORY = (
    shots(2, 12) + walk(1, 80) + action(16) + ticks(16)
    + shots(2, 30) + action(2) + ticks(61) + shots(2, 30)
    + walk(1, 255) + walk(1, 100)
)
ARENA_DEFEAT = walk(1, 255) * 2 + ticks(255) * 2
