"""Combat & Momentum emitters using rectangular segmented maps."""

from .angular import RADIUS, UNIT
from .combat import CombatCampaign
from .config import validate_levels
from .spatial import SegmentedBytes, SpatialEmitter, Tile, TileColumns
from .word import WordMath


def layout(width, height, spawn, objects, enemies=(), walls=()):
    rows = [["#" if x in (0, width - 1) or y in (0, height - 1) else "."
             for x in range(width)] for y in range(height)]
    for x0, y0, x1, y1 in walls:
        for y in range(y0, y1 + 1):
            for x in range(x0, x1 + 1):
                rows[y][x] = "#"
    for x, y, mark in objects:
        rows[y][x] = mark
    return tuple("".join(row) for row in rows), spawn, enemies


WORLDS = {
    "small": layout(24, 24, (2, 10), ((2, 11, "A"), (2, 12, "K"), (2, 13, "D"),
                                     (2, 16, "X"), (5, 14, "C")),
                    (("E", 2, 15),), ((3, 12, 3, 15), (1, 13, 1, 15))),
    "medium": layout(32, 32, (2, 16), ((5, 16, "A"), (6, 16, "G"), (7, 16, "C"), (28, 16, "X"),
                                      (21, 20, "C"), (24, 19, "H")),
                     (("E", 10, 16), ("Z", 19, 16)), ((12, 4, 12, 13), (12, 18, 12, 24),
                                                        (18, 21, 24, 21))),
    "large": layout(48, 48, (2, 24), ((44, 24, "X"), (20, 24, "A"), (32, 28, "G")),
                    (("T", 29, 24), ("Z", 38, 24)), ((15, 5, 15, 22), (15, 26, 15, 44))),
}


class BeyondCampaign(CombatCampaign):
    extra_tile_cell = 1
    extra_layer_cells = 3
    extra_ray_cells = 7
    scratch_capacity = 96

    def __init__(self, levels, fov=60, profile="medium"):
        self.world_width = len(levels[0][0][0])
        self.world_height = len(levels[0][0])
        if not (4 <= self.world_width <= 48 and 4 <= self.world_height <= 48):
            raise ValueError("segmented maps currently support 4 through 48 tiles per axis")
        levels = validate_levels(levels, width=self.world_width, height=self.world_height,
                                 enemy_slots=self.enemy_slots)
        self.map_store = None
        self.map_planes = iter(range(3))
        super().__init__(levels, fov, profile)

    def new_emitter(self):
        return SpatialEmitter(self.world_width)

    def position_cell(self, first=None, second=None):
        if first is None:
            first, second = self.bf.cells(2), self.bf.next_cell - 1
        return Tile(first, second)

    @property
    def world_size(self):
        return self.world_width * self.world_height

    def world_table(self):
        lane = next(self.map_planes)
        if self.map_store is None:
            self.map_store = SegmentedBytes(self.bf, self.world_width, self.world_height,
                                           planes=3, deferred=True)
        if lane == 1:
            # Campaign allocates its minimap planes after all framebuffer cells.
            self.map_store.allocate()
        return self.map_store.plane(lane)

    def static_table_cell(self, table, index):
        return table.at(index)

    def minimap_cells(self, index):
        terrain = self.visible_terrain.at(index)
        marker = self.map_enemies.at(index)
        return marker, terrain, marker + 1, marker + 2, marker + 3, marker, marker

    def tile_columns(self):
        return TileColumns(self.bf, self.view_width)

    def column_tile(self, tiles, column):
        return tiles.at(column)

    def layer_addresses(self, col):
        return (Tile(col + 7, col + 14), Tile(col + 8, col + 15), col + 9,
                (col + 10, col + 16), col + 11)

    def clear_layer_address(self, address):
        for cell in address if isinstance(address, tuple) else (address,):
            self.bf.clear(cell)

    def allocate_grid(self):
        bf = self.bf
        self.x_word, self.y_word = bf.cells(2), bf.cells(2)
        self.words = WordMath(bf)
        return super().allocate_grid()

    def spawn_angle(self, x, y):
        super().spawn_angle(x, y)
        self.words.word(self.x_word, x * UNIT + UNIT // 2)
        self.words.word(self.y_word, y * UNIT + UNIT // 2)

    def coordinates(self, position, x, y):
        self.bf.copy(position.x, x)
        self.bf.copy(position.y, y)

    def coordinate_tile(self, x, y, position):
        bf = self.bf
        with bf.scratch(2) as fraction:
            segment = fraction + 1
            for word, axis in ((x, position.x), (y, position.y)):
                self.math.split(word, UNIT, axis, fraction)
                bf.copy(word + 1, segment)
                with bf.loop(segment):
                    bf.add(segment, -1)
                    bf.add(axis, 16)

    def free_position(self, x, y, blocked):
        bf = self.bf
        bf.clear(blocked)
        with bf.scratch(8) as xx:
            yy, pos, terrain, hit = xx + 2, Tile(xx + 4, xx + 5), xx + 6, xx + 7
            for dx, dy in ((-RADIUS, -RADIUS), (RADIUS, -RADIUS),
                           (-RADIUS, RADIUS), (RADIUS, RADIUS)):
                with bf.zero(blocked):
                    self.words.copy_word(x, xx)
                    self.words.copy_word(y, yy)
                    self.words.add_constant(xx, dx)
                    self.words.add_constant(yy, dy)
                    self.coordinate_tile(xx, yy, pos)
                    self.maze.read(pos, terrain)
                    self.blocked(terrain, blocked)
                    self.enemy_at(pos, hit)
                    with bf.nonzero(hit):
                        bf.set(blocked, 1)

    def move_heading(self, angle, dx, on_enter, divisor=8):
        bf = self.bf
        with bf.scratch(8) as dy:
            candidate, blocked, terrain = dy + 1, dy + 3, dy + 4
            origin, changed = Tile(dy + 5, dy + 6), dy + 7
            self.lookup(angle, (dx, dy), movement=True)
            bf.copy(self.player, origin)
            for coordinate, mirror, remainder, delta, x_axis in (
                (self.x_word, self.x, self.x_error, dx, True),
                (self.y_word, self.y, self.y_error, dy, False),
            ):
                self.motion_delta(delta, remainder, divisor)
                self.words.copy_word(coordinate, candidate)
                self.words.signed_add_byte(candidate, delta)
                self.free_position(candidate if x_axis else self.x_word,
                                   self.y_word if x_axis else candidate, blocked)
                with bf.zero(blocked):
                    self.words.copy_word(candidate, coordinate)
                    bf.copy(coordinate, mirror)
                with bf.nonzero(blocked):
                    bf.clear(remainder)
            self.coordinate_tile(self.x_word, self.y_word, self.player)
            bf.set(changed, 1)
            with bf.same(origin, self.player):
                bf.clear(changed)
            with bf.nonzero(changed):
                self.maze.read(self.player, terrain)
                on_enter(terrain)

    def ray_distance(self, first, extra):
        self.bf.clear(extra)
        return first, extra

    def copy_ray_distance(self, source, destination):
        for a, b in zip(source, destination):
            self.bf.copy(a, b)

    def advance_distance(self, gap, distance):
        self.copy_ray_distance(gap, distance)
        self.bf.add(gap[1], 1)

    def depth_distance(self, distance, near, byte):
        """Convert gap + 16 * crossings when the result fits a byte."""
        bf = self.bf
        gap, crossings = distance
        with bf.scratch(2) as limit:
            count = limit + 1
            bf.set(limit, 16)
            self.math.less(crossings, limit, near)
            with bf.equal(crossings, 15):
                with bf.equal(gap, 16):
                    bf.clear(near)
            with bf.nonzero(near):
                bf.copy(gap, byte)
                bf.copy(crossings, count)
                with bf.loop(count):
                    bf.add(count, -1)
                    bf.add(byte, UNIT)

    def step_ray(self, position, direction, step, stride):
        bf = self.bf
        with bf.zero(direction):
            bf.add(position, stride)
        with bf.nonzero(direction):
            bf.add(position, -stride)

    def projection_band(self, distance, speed, correction, result):
        bf = self.bf
        # All eight thresholds are below 256 at the supported FOV.
        with bf.scratch(2) as near:
            byte = near + 1
            self.depth_distance(distance, near, byte)
            with bf.nonzero(near):
                super().projection_band(byte, speed, correction, result)
            with bf.zero(near):
                bf.set(result, self.depth_boundaries)

    def melee_range(self, distance, speed):
        bf = self.bf
        with bf.scratch(2) as near:
            byte = near + 1
            self.depth_distance(distance, near, byte)
            with bf.nonzero(near):
                super().melee_range(byte, speed)
            with bf.zero(near):
                bf.clear(self.target)

    def control_note(self):
        super().control_note()
        self.bf.literal(b"Beyond 256 technical map\n")


def generate_beyond(world="medium", *, levels=None, fov=60, profile="medium"):
    game = BeyondCampaign((WORLDS[world],) if levels is None else levels, fov, profile)
    game.packet_loop()
    return game.bf.source()
