"""Deterministic input recordings for the unmodified three-level maps."""


def ticks(count):
    return bytes([128, count])


def held(mask):
    return bytes([129, mask])


def action(mask):
    return bytes([132, mask])


def walk(mask, count):
    return held(mask) + ticks(count) + held(0)


def shots(count, delay):
    return (action(1) + ticks(delay)) * (count - 1) + action(1) + ticks(1)


INTRO = shots(2, 12) + walk(8, 32) + shots(2, 12) + walk(1, 72)
MID_SETUP = walk(4, 16) + walk(1, 16) + walk(8, 16) + action(4) + ticks(1)
MID_FIGHT = (
    action(16) + ticks(16) + shots(2, 30)
    + action(8) + ticks(30) + shots(2, 12)
)
MID_EXIT = walk(2, 16) + action(16) + ticks(16) + action(2) + ticks(61)
BOSS_START = INTRO + MID_SETUP + MID_FIGHT + MID_EXIT + walk(1, 80) + walk(4, 32)
VICTORY = (
    BOSS_START + shots(2, 30) + action(2) + ticks(61) + shots(2, 30)
    + walk(8, 7) + walk(1, 80) + walk(4, 32)
)
DEFEAT = BOSS_START + walk(8, 7) + walk(1, 80) + ticks(255) + ticks(255)
