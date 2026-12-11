"""Reusable emitters for a cardinal, turn-based Brainfuck grid engine."""

from .emitter import Emitter, IndexedBytes

WIDTH = 8
SLOPES = tuple(range(-8, 9))
HEIGHT = 11
DIRECTIONS = (-WIDTH, 1, WIDTH, -1)


def tile(x, y):
    return y * WIDTH + x


class GridEngine:
    """Tape layout, grid primitives and ray traversal independent of game rules."""

    view_width = len(SLOPES)
    view_height = HEIGHT
    world_width = WIDTH
    extra_tile_cell = 0
    extra_layer_cells = 0
    scratch_capacity = 64

    def new_emitter(self):
        return Emitter()

    def position_cell(self, first=None, second=None):
        return self.bf.cells() if first is None else first

    @property
    def world_size(self):
        return self.world_width ** 2

    def world_table(self):
        return IndexedBytes(self.bf, [0] * self.world_size)

    def static_table_cell(self, table, index):
        return table.base + 4 * index

    def cardinal_steps(self):
        return (-self.world_width, 1, self.world_width, -1)

    def __init__(self, enemy_slots=2):
        self.bf = bf = self.new_emitter()
        self.player = self.position_cell()
        self.facing, self.target = bf.cells(), bf.cells()
        self.forward, self.right, self.leftward = (bf.cells() for _ in range(3))
        self.running, self.command, self.acted = (bf.cells() for _ in range(3))
        self.enemies = [(self.position_cell(), bf.cells(), bf.cells()) for _ in range(enemy_slots)]
        self.kinds = tuple(bf.cells() for _ in self.enemies)
        bf.set(self.running, 1)

    def allocate_grid(self):
        bf = self.bf
        scratch_start = bf.cells(self.scratch_capacity)
        self.screen = bf.cells(self.view_height * self.view_width)
        self.maze = self.world_table()
        return scratch_start

    def finish_layout(self, scratch_start):
        self.bf.next_cell = scratch_start
        self.bf.scratch_limit = scratch_start + self.scratch_capacity

    def enemy_at(self, position, result):
        bf = self.bf
        bf.clear(result)
        for number, (enemy, hp, _) in enumerate(self.enemies, 1):
            with bf.same(position, enemy):
                with bf.nonzero(hp):
                    bf.set(result, number)


    def orientation(self):
        bf = self.bf
        directions = self.cardinal_steps()
        for facing, step in enumerate(directions):
            with bf.equal(self.facing, facing):
                bf.set(self.forward, step)
                bf.set(self.right, directions[(facing + 1) % 4])
                bf.set(self.leftward, directions[(facing - 1) % 4])


    def rotate(self, delta):
        bf = self.bf
        bf.add(self.facing, delta)
        with bf.equal(self.facing, 4 if delta == 1 else 255):
            bf.set(self.facing, 0 if delta == 1 else 3)


    def pixel(self, row, column):
        return self.screen + row * self.view_width + column


    def ray(self, column, slope):
        bf = self.bf
        with bf.scratch(10) as position:
            (active, ticks, forward_clock, side_clock, increments,
             depth_clock, depth, surface, pickup_seen) = (
                position + offset for offset in range(1, 10)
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
                            self.sample(position, active, surface, pickup_seen, center=False)
                # Forward boundaries fall on whole ticks. A lateral crossing
                # in the same tick occurs first or ties with the forward one.
                with bf.nonzero(active):
                    bf.add(forward_clock, -1)
                    with bf.zero(forward_clock):
                        bf.set(forward_clock, 4)
                        bf.add_from(self.forward, position)
                        self.sample(position, active, surface, pickup_seen, center=slope == 0)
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
                            self.surface_ink(surface, ink)
                            for row in range(HEIGHT // 2 - radius, HEIGHT // 2 + radius + 1):
                                bf.copy(ink, self.pixel(row, column))

            self.marker(pickup_seen, column)


    def draw_view(self):
        bf = self.bf
        self.orientation()
        bf.clear(self.target)
        for row in range(HEIGHT):
            for column in range(len(SLOPES)):
                bf.set(self.pixel(row, column), ord(" " if row <= HEIGHT // 2 else "."))
        for column, slope in enumerate(SLOPES):
            self.ray(column, slope)


    def load_terrain(self, rows):
        self.maze.load(0 if char == "." else ord(char) for row in rows for char in row)

    def read_key(self):
        self.bf.go(self.command)
        self.bf.emit(",")

    def offset_position(self, origin, offset, result, reverse=False):
        bf = self.bf
        bf.copy(origin, result)
        if reverse:
            with bf.scratch() as step:
                bf.copy(offset, step)
                with bf.loop(step):
                    bf.add(step, -1)
                    bf.add(result, -1)
        else:
            bf.add_from(offset, result)

    def blocked(self, terrain, result, *, enemy=False):
        bf = self.bf
        bf.clear(result)
        for surface in (b"#DX" if enemy else b"#D"):
            with bf.equal(terrain, surface):
                bf.set(result, 1)

    def move_player(self, offset, reverse, on_enter):
        bf = self.bf
        with bf.scratch(3) as candidate:
            terrain, blocked = candidate + 1, candidate + 2
            self.offset_position(self.player, offset, candidate, reverse)
            self.maze.read(candidate, terrain)
            self.blocked(terrain, blocked)
            with bf.zero(blocked):
                self.enemy_at(candidate, blocked)
                with bf.zero(blocked):
                    bf.copy(candidate, self.player)
                    on_enter(terrain)

    def enemy_step(self, enemy, direction, positive, negative):
        bf = self.bf
        with bf.scratch(3 + self.extra_tile_cell) as base:
            candidate = self.position_cell(base, base + 3)
            terrain, blocked = base + 1, base + 2
            self.offset_position(enemy, direction, candidate)
            self.maze.read(candidate, terrain)
            self.blocked(terrain, blocked, enemy=True)
            with bf.same(candidate, self.player):
                bf.set(blocked, 1)
            with bf.zero(blocked):
                self.enemy_at(candidate, blocked)
            with bf.zero(blocked):
                bf.copy(candidate, enemy)
            with bf.nonzero(blocked):
                with bf.scratch() as was_positive:
                    with bf.equal(direction, positive):
                        bf.set(was_positive, 1)
                    bf.set(direction, positive)
                    with bf.nonzero(was_positive):
                        bf.set(direction, negative)

    def number(self, value):
        """Display a bounded unsigned decimal value in the range 0 through 99."""
        bf = self.bf
        with bf.scratch(3) as remaining:
            tens, ones = remaining + 1, remaining + 2
            bf.copy(value, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                bf.add(ones, 1)
                with bf.equal(ones, 10):
                    bf.clear(ones)
                    bf.add(tens, 1)
            with bf.nonzero(tens):
                bf.add(tens, 48)
                bf.output(tens)
            bf.add(ones, 48)
            bf.output(ones)

    def heading(self, glyphs):
        for index, symbol in enumerate(glyphs):
            with self.bf.equal(self.facing, index):
                self.bf.literal(bytes([symbol]))

    def sample(self, position, active, surface, pickup_seen, center):
        bf = self.bf
        with bf.scratch(2) as terrain:
            occupant = terrain + 1
            self.maze.read(position, terrain)
            with bf.nonzero(terrain):
                for symbol in b"#DX":
                    with bf.equal(terrain, symbol):
                        bf.copy(terrain, surface)
                        bf.clear(active)
            with bf.nonzero(active):
                self.enemy_at(position, occupant)
                with bf.nonzero(occupant):
                    for number, kind in enumerate(self.kinds, 1):
                        with bf.equal(occupant, number):
                            bf.copy(kind, surface)
                            bf.clear(active)
                            self.spot_enemy(number - 1, position)
                            if center:
                                bf.copy(occupant, self.target)
                with bf.nonzero(active):
                    with bf.nonzero(terrain):
                        with bf.zero(pickup_seen):
                            bf.copy(terrain, pickup_seen)
                            self.spot_object(position, terrain)

    def spot_enemy(self, index, position):
        """Optional game or presentation hook."""

    def spot_object(self, position, terrain):
        """Optional game or presentation hook."""

    def surface_ink(self, surface, ink):
        bf = self.bf
        with bf.scratch() as special:
            bf.copy(surface, special)
            bf.add(special, -ord("#"))
            with bf.nonzero(special):
                bf.copy(surface, ink)

    def marker(self, pickup_seen, column):
        with self.bf.nonzero(pickup_seen):
            self.bf.copy(pickup_seen, self.pixel(HEIGHT // 2 + 1, column))

    def write_view(self, reticle=False):
        bf = self.bf
        for row in range(HEIGHT):
            bf.literal(b"|")
            for column in range(len(SLOPES)):
                if reticle and row == HEIGHT // 2 and column == len(SLOPES) // 2:
                    bf.literal(b"+")
                else:
                    bf.output(self.pixel(row, column))
            bf.literal(b"|\n")

    def coordinates(self, position, x, y):
        bf = self.bf
        bf.clear(x)
        bf.clear(y)
        with bf.scratch() as remaining:
            bf.copy(position, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                bf.add(x, 1)
                with bf.equal(x, self.world_width):
                    bf.clear(x)
                    bf.add(y, 1)

    def axis_delta(self, origin, destination, magnitude, negative):
        bf = self.bf
        bf.clear(negative)
        bf.copy(destination, magnitude)
        with bf.scratch(2) as remaining:
            step = remaining + 1
            bf.copy(origin, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                bf.copy(magnitude, step)
                with bf.zero(step):
                    bf.add(negative, 1)
                with bf.nonzero(step):
                    bf.add(magnitude, -1)
        bf.add_from(negative, magnitude)

    def relative_direction(self, attacker, result):
        """Emit 1 front, 2 right, 3 behind, 4 left, 0 same tile.

        The greater absolute component wins. Ties favor the view's axis.
        """
        bf = self.bf
        bf.clear(result)
        with bf.scratch(10) as px:
            py, ax, ay, dx, dy, nx, ny, axis, vy = range(px + 1, px + 10)
            self.coordinates(self.player, px, py)
            self.coordinates(attacker, ax, ay)
            self.axis_delta(px, ax, dx, nx)
            self.axis_delta(py, ay, dy, ny)
            bf.copy(dy, vy)
            with bf.loop(vy):
                bf.add(vy, -1)
                with bf.zero(dx):
                    bf.set(axis, 2)
                with bf.nonzero(dx):
                    bf.add(dx, -1)
            with bf.nonzero(dx):
                bf.set(axis, 1)
            for facing in range(4):
                with bf.equal(self.facing, facing):
                    with bf.zero(axis):
                        bf.set(axis, 1 if facing % 2 else 2)
                    with bf.equal(axis, 1):
                        with bf.zero(nx):
                            bf.set(result, (1 - facing) % 4 + 1)
                        with bf.nonzero(nx):
                            bf.set(result, (3 - facing) % 4 + 1)
                    with bf.equal(axis, 2):
                        with bf.zero(ny):
                            bf.set(result, (2 - facing) % 4 + 1)
                        with bf.nonzero(ny):
                            bf.set(result, -facing % 4 + 1)
            with bf.same(self.player, attacker):
                bf.clear(result)

    def deal_adjacent_damage(self, attacker, requested, health, actual):
        bf = self.bf
        bf.clear(actual)
        with bf.scratch(2 + self.extra_tile_cell) as base:
            nearby = self.position_cell(base, base + 2)
            remaining = base + 1
            for step in self.cardinal_steps():
                bf.copy(attacker, nearby)
                bf.add(nearby, step)
                with bf.same(nearby, self.player):
                    bf.copy(requested, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                with bf.nonzero(health):
                    bf.add(health, -1)
                    bf.add(actual, 1)
