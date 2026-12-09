"""Emit the game as Brainfuck. No game state is evaluated by this module."""

import argparse
from pathlib import Path

from .emitter import Emitter, IndexedBytes

MAP = (
    "########",
    "#..#...#",
    "#......#",
    "#.#....#",
    "#.....X#",
    "#...#..#",
    "#......#",
    "########",
)
MAPS = {
    "base": MAP,
    "crossing": (
        "########",
        "#......#",
        "#......#",
        "#..#.#.#",
        "#......#",
        "#.#..#X#",
        "#......#",
        "########",
    ),
}
WIDTH = 8
SLOPES = tuple(range(-8, 9))
HEIGHT = 11
DIRECTIONS = (-WIDTH, 1, WIDTH, -1)
WALL = 1
EXIT = 2


def tile(x, y):
    return y * WIDTH + x


class Game:
    def __init__(self, rows):
        self.bf = bf = Emitter()
        self.player, self.facing = bf.cells(), bf.cells()
        self.health, self.ammo, self.left = bf.cells(), bf.cells(), bf.cells()
        self.running, self.command, self.acted = bf.cells(), bf.cells(), bf.cells()
        self.patrol_clock, self.target = bf.cells(), bf.cells()
        self.forward, self.right, self.leftward = bf.cells(), bf.cells(), bf.cells()
        self.enemies = [tuple(bf.cells() for _ in range(3)) for _ in range(2)]
        self.screen = bf.cells(HEIGHT * len(SLOPES))
        self.maze = IndexedBytes(bf, [{".": 0, "#": WALL, "X": EXIT}[char]
                                      for row in rows for char in row])
        for address, value in (
            (self.player, tile(1, 2)), (self.facing, 1), (self.health, 5),
            (self.ammo, 8), (self.left, len(self.enemies)), (self.running, 1),
            (self.patrol_clock, 3),
        ):
            bf.set(address, value)
        for (position, hp, direction), start in zip(self.enemies, (tile(4, 2), tile(5, 4))):
            bf.set(position, start)
            bf.set(hp, 2)
            bf.set(direction, 1)

    def enemy_at(self, position, result):
        bf = self.bf
        bf.clear(result)
        for number, (enemy, hp, _) in enumerate(self.enemies, 1):
            with bf.same(position, enemy):
                with bf.nonzero(hp):
                    bf.set(result, number)

    def orientation(self):
        bf = self.bf
        for facing, step in enumerate(DIRECTIONS):
            with bf.equal(self.facing, facing):
                bf.set(self.forward, step)
                bf.set(self.right, DIRECTIONS[(facing + 1) % 4])
                bf.set(self.leftward, DIRECTIONS[(facing - 1) % 4])

    def move(self, offset, reverse=False):
        bf = self.bf
        with bf.scratch(3) as position:
            terrain, occupant = position + 1, position + 2
            bf.copy(self.player, position)
            if reverse:
                with bf.scratch() as step:
                    bf.copy(offset, step)
                    with bf.loop(step):
                        bf.add(step, -1)
                        bf.add(position, -1)
            else:
                bf.add_from(offset, position)
            self.maze.read(position, terrain)
            with bf.scratch() as allowed:
                with bf.zero(terrain):
                    bf.set(allowed, 1)
                with bf.equal(terrain, EXIT):
                    bf.set(allowed, 1)
                with bf.consume_if(allowed):
                    self.enemy_at(position, occupant)
                    with bf.zero(occupant):
                        bf.copy(position, self.player)

    def shoot(self):
        bf = self.bf
        with bf.nonzero(self.ammo):
            bf.add(self.ammo, -1)
            for number, (_, hp, _) in enumerate(self.enemies, 1):
                with bf.equal(self.target, number):
                    bf.add(hp, -1)
                    with bf.zero(hp):
                        bf.add(self.left, -1)

    def rotate(self, delta):
        bf = self.bf
        bf.add(self.facing, delta)
        with bf.equal(self.facing, 4 if delta == 1 else 255):
            bf.set(self.facing, 0 if delta == 1 else 3)

    def patrol(self, enemy, direction):
        bf = self.bf
        with bf.scratch(4) as candidate:
            terrain, occupant, blocked = candidate + 1, candidate + 2, candidate + 3
            bf.copy(enemy, candidate)
            bf.add_from(direction, candidate)
            self.maze.read(candidate, terrain)
            with bf.nonzero(terrain):
                bf.set(blocked, 1)
            self.enemy_at(candidate, occupant)
            with bf.nonzero(occupant):
                bf.set(blocked, 1)
            with bf.same(candidate, self.player):
                bf.set(blocked, 1)
            with bf.zero(blocked):
                bf.copy(candidate, enemy)
            with bf.consume_if(blocked):
                with bf.scratch() as previous:
                    bf.copy(direction, previous)
                    bf.set(direction, 1)
                    with bf.equal(previous, 1):
                        bf.set(direction, -1)

    def enemy_turn(self):
        bf = self.bf
        bf.add(self.patrol_clock, -1)
        for enemy, hp, direction in self.enemies:
            with bf.nonzero(hp):
                with bf.zero(self.patrol_clock):
                    self.patrol(enemy, direction)
                with bf.scratch() as adjacent:
                    for step in DIRECTIONS:
                        bf.copy(enemy, adjacent)
                        bf.add(adjacent, step)
                        with bf.same(adjacent, self.player):
                            with bf.nonzero(self.health):
                                bf.add(self.health, -1)
        with bf.zero(self.patrol_clock):
            bf.set(self.patrol_clock, 3)

    def sample(self, position, active, surface, center):
        bf = self.bf
        with bf.scratch(2) as terrain:
            occupant = terrain + 1
            self.maze.read(position, terrain)
            with bf.nonzero(terrain):
                bf.copy(terrain, surface)
                bf.clear(active)
            with bf.nonzero(active):
                self.enemy_at(position, occupant)
                with bf.nonzero(occupant):
                    bf.set(surface, 3)
                    bf.clear(active)
                    if center:
                        bf.copy(occupant, self.target)

    def pixel(self, row, column):
        return self.screen + row * len(SLOPES) + column

    def ray(self, column, slope):
        bf = self.bf
        with bf.scratch(9) as position:
            active, ticks, forward_clock, side_clock, increments, depth_clock, depth, surface = (
                position + offset for offset in range(1, 9)
            )
            bf.copy(self.player, position)
            for cell, value in ((active, 1), (ticks, 28), (forward_clock, 2),
                                (side_clock, 16), (depth_clock, 4)):
                bf.set(cell, value)
            with bf.loop(ticks):
                bf.add(ticks, -1)
                if slope:
                    bf.set(increments, abs(slope))
                    with bf.loop(increments):
                        bf.add(increments, -1)
                        bf.add(side_clock, -1)
                        with bf.zero(side_clock):
                            bf.set(side_clock, 32)
                            offset = self.right if slope > 0 else self.leftward
                            bf.add_from(offset, position)
                            self.sample(position, active, surface, center=False)
                # Forward boundaries fall on whole ticks. A lateral crossing
                # in the same tick occurs first or ties with the forward one.
                with bf.nonzero(active):
                    bf.add(forward_clock, -1)
                    with bf.zero(forward_clock):
                        bf.set(forward_clock, 4)
                        bf.add_from(self.forward, position)
                        self.sample(position, active, surface, center=slope == 0)
                with bf.zero(active):
                    bf.clear(ticks)
                with bf.nonzero(active):
                    bf.add(depth_clock, -1)
                    with bf.zero(depth_clock):
                        bf.set(depth_clock, 4)
                        bf.add(depth, 1)
            with bf.nonzero(surface):
                for level, (radius, glyph) in enumerate(zip((5, 3, 2, 1, 1, 0, 0), b"@#*+=-:")):
                    with bf.equal(depth, level):
                        with bf.scratch() as ink:
                            bf.set(ink, glyph)
                            with bf.equal(surface, EXIT):
                                bf.set(ink, ord("X"))
                            with bf.equal(surface, 3):
                                bf.set(ink, ord("E"))
                            for row in range(HEIGHT // 2 - radius, HEIGHT // 2 + radius + 1):
                                bf.copy(ink, self.pixel(row, column))

    def render(self):
        bf = self.bf
        self.orientation()
        bf.clear(self.target)
        for row in range(HEIGHT):
            for column in range(len(SLOPES)):
                bf.set(self.pixel(row, column), ord(" " if row <= HEIGHT // 2 else "."))
        for column, slope in enumerate(SLOPES):
            self.ray(column, slope)
        bf.literal(b"\x0cBFDOOM\n")
        with bf.scratch() as digit:
            for label, value in ((b"HP ", self.health), (b"  AMMO ", self.ammo),
                                 (b"  LEFT ", self.left)):
                bf.literal(label)
                bf.copy(value, digit)
                bf.add(digit, ord("0"))
                bf.output(digit)
            bf.literal(b"  DIR ")
            for facing, direction in enumerate(b"NESW"):
                with bf.equal(self.facing, facing):
                    bf.literal(bytes([direction]))
        bf.literal(b"\n")
        for row in range(HEIGHT):
            bf.literal(b"|")
            for column in range(len(SLOPES)):
                bf.output(self.pixel(row, column))
            bf.literal(b"|\n")
        bf.literal(b"Defeat both sentries and reach X.\n")
        bf.literal(b"WASD move  Q/E turn  F fire  . wait  X quit\n")

    def turn_loop(self):
        bf = self.bf
        with bf.loop(self.running):
            self.render()
            with bf.scratch() as on_exit:
                self.maze.read(self.player, on_exit)
                with bf.equal(on_exit, EXIT):
                    with bf.zero(self.left):
                        bf.literal(b"VICTORY\n")
                        bf.clear(self.running)
                with bf.zero(self.health):
                    bf.literal(b"DEFEAT\n")
                    bf.clear(self.running)
            with bf.nonzero(self.running):
                self.read_turn()

    def read_turn(self):
        bf = self.bf
        bf.clear(self.acted)
        with bf.scratch() as waiting:
            bf.set(waiting, 1)
            with bf.loop(waiting):
                bf.go(self.command)
                bf.emit(",")
                for key in (0, ord("x")):
                    with bf.equal(self.command, key):
                        bf.clear(self.running)
                        bf.clear(waiting)
                actions = {
                    "w": lambda: self.move(self.forward),
                    "s": lambda: self.move(self.forward, reverse=True),
                    "a": lambda: self.move(self.leftward),
                    "d": lambda: self.move(self.right),
                    "q": lambda: self.rotate(-1),
                    "e": lambda: self.rotate(1),
                    "f": self.shoot,
                    ".": lambda: None,
                }
                for key, action in actions.items():
                    with bf.equal(self.command, ord(key)):
                        action()
                        bf.set(self.acted, 1)
                        bf.clear(waiting)
        with bf.nonzero(self.acted):
            self.enemy_turn()


def generate(map_name="base"):
    game = Game(MAPS[map_name])
    game.turn_loop()
    return game.bf.source()


if __name__ == "__main__":
    directory = Path(__file__).resolve().parents[1]
    parser = argparse.ArgumentParser(description="Generate a BFDOOM Brainfuck program.")
    parser.add_argument("--map", choices=MAPS, default="base")
    parser.add_argument("--output", type=Path, default=directory / "doom.bf")
    args = parser.parse_args()
    args.output.write_bytes(generate(args.map))
