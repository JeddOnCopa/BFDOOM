import unittest
from fractions import Fraction

from bfdoom.build import Game
from bfdoom.vm import compile_source
from tests.raycast_oracle import first_surface, projected_column
from tests.test_vm import execute

OPEN = (
    "########",
    "#......#",
    "#......#",
    "#......#",
    "#......#",
    "#......#",
    "#......#",
    "########",
)
VECTORS = ((0, -1), (1, 0), (0, 1), (-1, 0))


def place(rows, *objects):
    grid = [list(row) for row in rows]
    for x, y, char in objects:
        grid[y][x] = char
    return tuple("".join(row) for row in grid)


class RaycastTests(unittest.TestCase):
    def check_scene(self, rows, origin, facing=1, enemies=()):
        game = Game(rows)
        game.bf.set(game.player, origin[1] * 8 + origin[0])
        game.bf.set(game.facing, facing)
        for index, (position, hp, _) in enumerate(game.enemies):
            game.bf.set(hp, int(index < len(enemies)))
            if index < len(enemies):
                x, y = enemies[index]
                game.bf.set(position, y * 8 + x)
        game.render()
        lines = execute(compile_source(game.bf.source())).decode("ascii").split("\n")
        columns = list(zip(*(row[1:-1] for row in lines[2:13])))
        forward, lateral = VECTORS[facing], VECTORS[(facing + 1) % 4]
        expected = []
        for slope in range(-8, 9):
            _, time, surface = first_surface(rows, origin, forward, lateral, slope, enemies)
            expected.append(projected_column(time, surface))
        self.assertEqual(["".join(column) for column in columns], expected)
        return expected

    def test_distances_and_projected_heights(self):
        for x, distance, height in ((6, 2, 11), (5, 6, 7), (4, 10, 5),
                                    (3, 14, 3), (2, 18, 3), (1, 22, 1)):
            with self.subTest(x=x):
                self.assertEqual(first_surface(OPEN, (x, 3), (1, 0), (0, 1), 0),
                                 ((7, 3), Fraction(distance), "#"))
                center = self.check_scene(OPEN, (x, 3))[8]
                self.assertEqual(sum(char in "@#*+=-:" for char in center), height)

    def test_corner_ties_lateral_then_diagonal_for_both_signs(self):
        for sign in (-1, 1):
            with self.subTest(sign=sign):
                origin = (3, 3)
                flank = 3 + sign
                blocked = place(OPEN, (3, flank, "X"), (4, 3, "#"), (4, flank, "#"))
                diagonal = place(OPEN, (4, 3, "#"), (4, flank, "X"))
                for rows, hit in ((blocked, (3, flank)), (diagonal, (4, flank))):
                    self.assertEqual(first_surface(rows, origin, (1, 0), (0, 1), sign * 8),
                                     (hit, Fraction(2), "X"))
                    column = self.check_scene(rows, origin)[8 + sign * 8]
                    self.assertEqual(column, "X" * 11)

    def test_obstacles_occlude_enemies_and_exit(self):
        origin = (2, 3)
        enemies = ((5, 3),)
        for obstacle, expected in (("#", "@"), ("X", "X"), (".", "E")):
            with self.subTest(obstacle=obstacle):
                rows = place(OPEN, (3, 3, obstacle), (6, 3, "X"))
                columns = self.check_scene(rows, origin, enemies=enemies)
                self.assertEqual(columns[8][5], expected)

    def test_asymmetric_obstacles_in_every_orientation(self):
        rows = place(OPEN, (4, 2, "#"), (2, 5, "#"), (5, 4, "X"))
        for facing in range(4):
            with self.subTest(facing=facing):
                self.check_scene(rows, (3, 3), facing, enemies=((2, 3), (5, 5)))
