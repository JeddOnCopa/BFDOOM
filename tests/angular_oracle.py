"""Independent geometric oracle for quantized integer rays."""

from fractions import Fraction
from math import cos, sin, tau


def components(angle):
    return round(64 * cos(tau * angle / 256)), round(64 * sin(tau * angle / 256))


def cast(rows, origin, angle, correction=64, entities=None, max_depth=6):
    entities = entities or {}
    vector = components(angle)
    cell = [position // 16 for position in origin]
    crossings = []
    for axis, speed in enumerate(vector):
        if not speed:
            continue
        step = 1 if speed > 0 else -1
        start = cell[axis] + (step > 0)
        extent = len(rows[0]) if axis == 0 else len(rows)
        for boundary in range(start, extent + 1 if step > 0 else -1, step):
            distance = (16 * boundary - origin[axis]) * step
            crossings.append((Fraction(distance, abs(speed)), axis, step))
    marker = 0
    for distance, axis, step in sorted(crossings):
        cell[axis] += step
        x, y = cell
        terrain = rows[y][x]
        target, surface = entities.get((x, y), (0, terrain))
        if target or terrain in "#DX":
            depth = distance * correction / 16
            ceiling = -(-depth.numerator // depth.denominator)
            return ord(surface), min(max_depth, max(0, ceiling - 1)), target, marker
        if not marker and terrain != ".":
            marker = ord(terrain)
    raise AssertionError("closed maps must terminate every ray")
