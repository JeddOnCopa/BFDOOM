"""Independent geometric reference used exclusively by tests."""

from fractions import Fraction


def first_surface(terrain, origin, forward, lateral, slope, enemies=()):
    """Intersect a continuous ray with grid lines, ordered by exact time."""
    velocity = tuple(8 * f + slope * r for f, r in zip(forward, lateral))
    crossings = []
    for axis, speed in enumerate(velocity):
        if not speed:
            continue
        step = 1 if speed > 0 else -1
        center = Fraction(origin[axis]) + Fraction(1, 2)
        first = origin[axis] + (step > 0)
        size = len(terrain[0]) if axis == 0 else len(terrain)
        borders = range(first, size + 1 if step > 0 else -1, step)
        for border in borders:
            time = (border - center) * 32 / speed
            crossings.append((time, bool(forward[axis]), axis, step))

    cell = list(origin)
    for time, _, axis, step in sorted(crossings):
        cell[axis] += step
        x, y = cell
        surface = terrain[y][x]
        if surface in "#DX":
            return (x, y), time, surface
        if (x, y) in enemies:
            return (x, y), time, enemies[(x, y)] if isinstance(enemies, dict) else "E"
    raise AssertionError("fixture must have a closed border")


def projected_column(time, surface):
    from math import ceil

    band = (ceil(time) - 1) // 4
    diameter = (11, 7, 5, 3, 3, 1, 1)[band]
    ink = "@#*+=-:"[band] if surface == "#" else surface
    background = "      ....."
    margin = (len(background) - diameter) // 2
    return background[:margin] + ink * diameter + background[margin + diameter:]
