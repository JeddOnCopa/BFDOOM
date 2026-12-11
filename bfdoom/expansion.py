"""Compile the first byte-addressable large-map campaign."""

from .config import validate_levels
from .immersion import ImmersionCampaign

WIDTH = 16
SLOTS = 4
EXPERIMENTS = {"A": (16, 4), "B": (24, 6), "C": (32, 8), "D": (40, 12), "E": (64, 20)}


def layout(walls, objects, spawn, enemies):
    grid = [["#" if x in (0, WIDTH - 1) or y in (0, WIDTH - 1) else "."
             for x in range(WIDTH)] for y in range(WIDTH)]
    for x0, y0, x1, y1 in walls:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                grid[y][x] = "#"
    for x, y, glyph in objects:
        grid[y][x] = glyph
    return tuple("".join(row) for row in grid), spawn, enemies


LEVEL_NAMES = ("Transit Hall", "Split Galleries", "Compiler Court")
LEVELS = (
    layout(
        ((1, 4, 4, 4), (6, 4, 10, 4), (12, 4, 14, 4),
         (3, 10, 7, 10), (9, 10, 12, 10), (7, 11, 7, 13),
         (5, 6, 5, 6), (10, 6, 10, 6), (5, 8, 5, 8), (10, 8, 10, 8)),
        ((14, 7, "X"), (2, 7, "A"), (10, 3, "H"), (12, 11, "A")),
        (1, 7), (("E", 5, 7), ("E", 7, 7), ("E", 9, 7), ("E", 12, 7)),
    ),
    layout(
        ((4, 1, 4, 4), (4, 6, 4, 7), (4, 9, 4, 11),
         (8, 4, 12, 4), (8, 10, 12, 10), (9, 2, 9, 3),
         (4, 13, 10, 13), (12, 12, 12, 14), (11, 6, 11, 6), (11, 9, 11, 9)),
        ((14, 8, "X"), (4, 5, "D"), (3, 5, "K"), (2, 8, "G"), (3, 8, "C"),
         (13, 3, "H"), (10, 12, "A")),
        (1, 8), (("S", 6, 8), ("E", 8, 8), ("T", 10, 8), ("E", 12, 8)),
    ),
    layout(
        ((1, 5, 4, 5), (1, 11, 4, 11), (4, 6, 4, 7), (4, 9, 4, 10),
         (7, 3, 12, 3), (7, 13, 12, 13),
         (8, 5, 8, 5), (11, 5, 11, 5), (8, 11, 8, 11), (11, 11, 11, 11)),
        ((14, 8, "X"), (2, 8, "C"), (3, 8, "A"), (3, 9, "H"), (13, 12, "C")),
        (1, 8), (("E", 6, 8), ("E", 8, 8), ("E", 10, 8), ("Z", 12, 8)),
    ),
)


class ExpansionCampaign(ImmersionCampaign):
    world_width = WIDTH
    enemy_slots = SLOTS
    depth_boundaries = 8

    def heights(self):
        return tuple(round(radius * (self.view_height // 2) / 10)
                     for radius in (10, 6, 4, 3, 2, 2, 1, 0, 0))

    def background(self, row):
        horizon = self.view_height // 2
        distance = abs(row - horizon)
        # Sparse ceiling ribs and alternating floor courses converge toward the horizon.
        if row < horizon:
            self.paint(row, "~" if distance in (3, 6, 10) else " ", 1)
        else:
            self.paint(row, "." if distance else " ", 0 if distance in (2, 5, 9) else 1)

    def minimap_cells(self, index):
        marker = self.static_table_cell(self.map_enemies, index)
        terrain = self.static_table_cell(self.visible_terrain, index)
        return marker, terrain, marker + 1, terrain + 1, terrain + 2, terrain + 3, marker + 2

    def write_minimap(self):
        bf = self.bf
        with bf.scratch() as facing:
            for index, glyph in enumerate(b"^>v<"):
                with bf.equal(self.facing, index):
                    bf.set(facing, glyph)
            self.map_enemies.write(self.player, facing)
        for index in range(self.world_size):
            marker, terrain, show_terrain, blank, saved, output, newline = self.minimap_cells(index)
            bf.set(show_terrain, 1)
            with bf.loop(marker):
                bf.output(marker)
                bf.clear(marker)
                bf.clear(show_terrain)
            with bf.consume_if(show_terrain):
                bf.set(blank, 1)
                with bf.loop(terrain):
                    bf.output(terrain)
                    bf.transfer(terrain, saved)
                    bf.clear(blank)
                bf.transfer(saved, terrain)
                with bf.consume_if(blank):
                    bf.set(output, ord("."))
                    bf.output(output)
                    bf.clear(output)
            if index % self.world_width == self.world_width - 1:
                bf.set(newline, 10)
                bf.output(newline)
                bf.clear(newline)

    def control_note(self):
        super().control_note()
        for number, name in enumerate(LEVEL_NAMES, 1):
            with self.bf.equal(self.level, number):
                self.bf.literal(name.encode("ascii") + b"\n")


def generate_expansion(levels=LEVELS, fov=60, profile="medium"):
    checked = validate_levels(levels, width=WIDTH, enemy_slots=SLOTS)
    game = ExpansionCampaign(checked, fov, profile)
    game.packet_loop()
    return game.bf.source()
