"""v0.2.0 single-map rules, retained for byte-for-byte compatibility."""

from .emitter import Emitter, IndexedBytes
from .engine import DIRECTIONS, HEIGHT, SLOPES, GridEngine, tile

MAP = (
    "########",
    "#..#...#",
    "#......#",
    "#.#....#",
    "#A....X#",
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
        "#A.....#",
        "#.#..#X#",
        "#......#",
        "########",
    ),
}
WALL = 1
EXIT = 2
ENEMY = 3
PICKUP = 4
CAPACITY = 6
INITIAL_RESERVE = 12
PICKUP_ROUNDS = 6
RELOADED = 1
COLLECTED = 2


class Game(GridEngine):
    def __init__(self, rows):
        self.bf = bf = Emitter()
        self.player, self.facing = bf.cells(), bf.cells()
        self.health, self.magazine, self.left = bf.cells(), bf.cells(), bf.cells()
        self.reserve, self.pickup_available, self.message = bf.cells(), bf.cells(), bf.cells()
        self.running, self.command, self.acted = bf.cells(), bf.cells(), bf.cells()
        self.patrol_clock, self.target = bf.cells(), bf.cells()
        self.forward, self.right, self.leftward = bf.cells(), bf.cells(), bf.cells()
        self.enemies = [tuple(bf.cells() for _ in range(3)) for _ in range(2)]
        self.screen = bf.cells(HEIGHT * len(SLOPES))
        self.maze = IndexedBytes(bf, [{".": 0, "#": WALL, "X": EXIT, "A": PICKUP}[char]
                                      for row in rows for char in row])
        for address, value in (
            (self.player, tile(1, 2)), (self.facing, 1), (self.health, 5),
            (self.magazine, CAPACITY), (self.reserve, INITIAL_RESERVE),
            (self.pickup_available, 1), (self.left, len(self.enemies)), (self.running, 1),
            (self.patrol_clock, 3),
        ):
            bf.set(address, value)
        for (position, hp, direction), start in zip(self.enemies, (tile(4, 2), tile(5, 4))):
            bf.set(position, start)
            bf.set(hp, 2)
            bf.set(direction, 1)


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
                with bf.equal(terrain, PICKUP):
                    bf.set(allowed, 1)
                with bf.consume_if(allowed):
                    self.enemy_at(position, occupant)
                    with bf.zero(occupant):
                        bf.copy(position, self.player)
                        with bf.equal(terrain, PICKUP):
                            with bf.consume_if(self.pickup_available):
                                bf.add(self.reserve, PICKUP_ROUNDS)
                                bf.set(self.message, COLLECTED)


    def shoot(self):
        bf = self.bf
        with bf.zero(self.magazine):
            bf.literal(b"Magazine empty. Press R to reload.\n")
        with bf.nonzero(self.magazine):
            bf.add(self.magazine, -1)
            bf.set(self.acted, 1)
            for number, (_, hp, _) in enumerate(self.enemies, 1):
                with bf.equal(self.target, number):
                    bf.add(hp, -1)
                    with bf.zero(hp):
                        bf.add(self.left, -1)


    def reload(self):
        bf = self.bf
        with bf.scratch(2) as space:
            loaded = space + 1
            bf.set(space, CAPACITY)
            bf.copy(self.magazine, loaded)
            with bf.loop(loaded):
                bf.add(loaded, -1)
                bf.add(space, -1)
            with bf.nonzero(space):
                with bf.zero(self.reserve):
                    bf.literal(b"Reserve empty.\n")
                with bf.nonzero(self.reserve):
                    bf.set(self.acted, 1)
                    bf.set(self.message, RELOADED)
                    with bf.loop(space):
                        bf.add(space, -1)
                        with bf.zero(self.reserve):
                            bf.clear(space)
                        with bf.nonzero(self.reserve):
                            bf.add(self.reserve, -1)
                            bf.add(self.magazine, 1)


    def patrol(self, enemy, direction):
        bf = self.bf
        with bf.scratch(4) as candidate:
            terrain, occupant, blocked = candidate + 1, candidate + 2, candidate + 3
            bf.copy(enemy, candidate)
            bf.add_from(direction, candidate)
            self.maze.read(candidate, terrain)
            with bf.equal(terrain, PICKUP):
                bf.clear(terrain)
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


    def sample(self, position, active, surface, pickup_seen, center):
        bf = self.bf
        with bf.scratch(2) as terrain:
            occupant = terrain + 1
            self.maze.read(position, terrain)
            with bf.equal(terrain, PICKUP):
                bf.clear(terrain)
                with bf.nonzero(self.pickup_available):
                    bf.set(pickup_seen, 1)
            with bf.nonzero(terrain):
                bf.copy(terrain, surface)
                bf.clear(active)
            with bf.nonzero(active):
                self.enemy_at(position, occupant)
                with bf.nonzero(occupant):
                    bf.set(surface, ENEMY)
                    bf.clear(active)
                    if center:
                        bf.copy(occupant, self.target)


    def surface_ink(self, surface, ink):
        bf = self.bf
        with bf.equal(surface, EXIT):
            bf.set(ink, ord("X"))
        with bf.equal(surface, ENEMY):
            bf.set(ink, ord("E"))


    def marker(self, pickup_seen, column):
        bf = self.bf
        with bf.nonzero(pickup_seen):
            bf.set(self.pixel(HEIGHT // 2 + 1, column), ord("A"))


    def output_reserve(self):
        bf = self.bf
        with bf.scratch(3) as remaining:
            tens, ones = remaining + 1, remaining + 2
            bf.copy(self.reserve, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                bf.add(ones, 1)
                with bf.equal(ones, 10):
                    bf.clear(ones)
                    bf.add(tens, 1)
            with bf.nonzero(tens):
                bf.add(tens, ord("0"))
                bf.output(tens)
            bf.add(ones, ord("0"))
            bf.output(ones)


    def render(self):
        bf = self.bf
        self.draw_view()
        bf.literal(b"\x0cBFDOOM\n")
        with bf.scratch() as digit:
            for label, value in ((b"HP ", self.health), (b"  MAG ", self.magazine),
                                 (b"  RES ", self.reserve), (b"  LEFT ", self.left)):
                bf.literal(label)
                if value == self.reserve:
                    self.output_reserve()
                else:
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
        with bf.equal(self.message, RELOADED):
            bf.literal(b"Reloaded.\n")
            with bf.zero(self.reserve):
                bf.literal(b"Reserve empty.\n")
        with bf.equal(self.message, COLLECTED):
            bf.literal(f"Ammo collected: +{PICKUP_ROUNDS} reserve.\n".encode("ascii"))
        bf.clear(self.message)
        bf.literal(b"WASD move  Q/E turn  F fire  R reload  . wait  X quit\n")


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
                    ".": lambda: None,
                }
                for key, action in actions.items():
                    with bf.equal(self.command, ord(key)):
                        action()
                        bf.set(self.acted, 1)
                        bf.clear(waiting)
                for key, action in (("f", self.shoot), ("r", self.reload)):
                    with bf.equal(self.command, ord(key)):
                        action()
                        with bf.nonzero(self.acted):
                            bf.clear(waiting)
        with bf.nonzero(self.acted):
            self.enemy_turn()


