"""Validation and conversion of static level configurations."""

import json

from .engine import WIDTH
from .levels import ENEMY_HEALTH


def validate_levels(levels, *, width=WIDTH, height=None, enemy_slots=2):
    height = width if height is None else height
    if not 1 <= len(levels) <= 255:
        raise ValueError("expected 1 to 255 levels")
    for number, (rows, spawn, enemies) in enumerate(levels, 1):
        def reject(message):
            raise ValueError(f"level {number}: {message}")

        if len(rows) != height or any(not isinstance(row, str) or len(row) != width for row in rows):
            reject(f"each level must be {width} by {height}")
        if any(char not in "#.DXACGHK" for row in rows for char in row):
            reject("unknown terrain symbol")
        if (rows[0] != "#" * width or rows[-1] != "#" * width
                or any(row[0] != "#" or row[-1] != "#" for row in rows)):
            reject("the map perimeter must be solid")
        terrain = "".join(rows)
        if terrain.count("X") != 1:
            reject("expected exactly one exit")
        if "D" in terrain and "K" not in terrain:
            reject("doors require a key in the same level")

        def floor(position, allowed):
            return (len(position) == 2 and
                    all(type(n) is int and 0 < n < limit - 1
                        for n, limit in zip(position, (width, height)))
                    and rows[position[1]][position[0]] in allowed)

        if not floor(spawn, ".ACGHK"):
            reject("spawn must be on an interior walkable tile")
        occupied = {tuple(spawn)}
        if len(enemies) > enemy_slots:
            reject("up to two enemies are supported" if enemy_slots == 2
                   else f"up to {enemy_slots} enemies are supported")
        for kind, x, y in enemies:
            if not isinstance(kind, str) or kind not in ENEMY_HEALTH:
                reject("unknown enemy type")
            if not floor((x, y), ".") or (x, y) in occupied:
                reject("enemy spawn must be on an unoccupied interior floor tile")
            occupied.add((x, y))
    return levels


def read_config(path):
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or set(data) != {"levels"} or not isinstance(data["levels"], list):
        raise ValueError('expected an object with a "levels" array')
    parsed = []
    for item in data["levels"]:
        if not isinstance(item, dict) or set(item) != {"rows", "spawn", "enemies"}:
            raise ValueError("each level must define rows, spawn, and enemies")
        rows, spawn, enemies = (item[key] for key in ("rows", "spawn", "enemies"))
        if not all(isinstance(entry, list) for entry in (rows, spawn, enemies)):
            raise ValueError("rows, spawn, and enemies must be arrays")
        if any(not isinstance(enemy, list) or len(enemy) != 3 for enemy in enemies):
            raise ValueError("enemy entries must contain a kind, x, and y")
        parsed.append((tuple(rows), tuple(spawn), tuple(tuple(enemy) for enemy in enemies)))
    return validate_levels(tuple(parsed))
