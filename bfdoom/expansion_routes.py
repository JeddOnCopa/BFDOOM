"""Deterministic routes for the 16 × 16 Expansion candidate."""

from .realtime_routes import action, held, shots, ticks, walk


def reload_weapon(delay):
    return action(2) + ticks(delay + 1)


FIRST_CLEAR = shots(6, 12) + reload_weapon(45) + shots(2, 12)
FIRST = FIRST_CLEAR + walk(1, 200)
SECOND = (
    held(1) + (action(1) + ticks(12)) * 2 + held(0) + shots(2, 12)
    + action(16) + ticks(16) + shots(2, 30)
    + reload_weapon(60) + shots(1, 30) + walk(1, 176)
)
COURT = FIRST + SECOND
VICTORY = (
    COURT + walk(1, 16) + shots(1, 30)
    + (reload_weapon(60) + shots(2, 30)) * 3 + walk(1, 184)
)
DEFEAT = COURT + walk(1, 255) + ticks(255) + ticks(255)
