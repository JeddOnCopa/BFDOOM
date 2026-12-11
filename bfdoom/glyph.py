"""Compile monochromatic materials and transparent masks into Brainfuck."""

from math import cos, tau

from .angular import SCALE, angle_columns
from .emitter import IndexedBytes
from .realtime import RealTimeCampaign

PROFILES = {"legacy": (17, 11), "low": (25, 15), "medium": (33, 21)}

# Source terrain/entity bytes stay compatible with the campaign and minimap.
# The palette indices refer to ANSI foreground codes in PALETTE.
PALETTE = (37, 90, 97, 33, 93, 91, 95, 92, 96)
DOOR = ("#####", "#####", "#...#", "#.###", "#.###", "#...#", "#####")
SPRITES = {
    "E": ("S", 5, ("..#..", ".###.", ".#.#.", "#####", "#.#.#", ".###.", ".#.#.")),
    "S": ("L", 5, (".#.#.", ".###.", "..#..", ".###.", "#.#.#", "..#..", ".#.#.")),
    "T": ("T", 5, (".....", ".###.", ".#.#.", "#####", "#####", ".###.", "##.##")),
    "Z": ("C", 6, ("#...#", "##.##", ".###.", ".#.#.", "#####", "#####", "#.#.#")),
    "A": ("A", 7, ("#####", "#.#.#", "#####")),
    "C": ("A", 7, (".###.", "#####", "#####")),
    "G": ("G", 8, ("#####", "..##.", "..#..")),
    "K": ("K", 3, (".###.", ".#.#.", ".###.", "..#..", "..##.")),
    "H": ("H", 7, ("#####", "#.#.#", "#####", "#.#.#", "#####")),
}


class GlyphCampaign(RealTimeCampaign):
    sprite_catalog = SPRITES
    visual_effects = False
    solid_mask_fill = " "

    def __init__(self, levels, fov, profile="legacy"):
        self.view_width, self.view_height = PROFILES[profile]
        self.glyph_offsets = self.camera_offsets(fov)
        super().__init__(levels, fov)

    def camera_offsets(self, fov):
        angle_columns(fov)  # Apply the angular engine's field-of-view contract.
        return tuple(round((column - self.view_width // 2) * fov * 256 /
                           ((self.view_width - 1) * 360))
                     for column in range(self.view_width))

    def ray_offsets(self):
        return self.glyph_offsets

    def allocate_grid(self):
        scratch = super().allocate_grid()
        bf = self.bf
        self.column_pixels = bf.cells(self.view_height)
        self.column_inks = bf.cells(self.view_height)
        self.wall_tiles, self.layer_tiles, self.layer_depths, self.wall_slots, self.layer_slots = (
            self.tile_columns() if index < 2 else IndexedBytes(bf, [0] * self.view_width)
            for index in range(5)
        )
        self.right_span = bf.cells(self.view_width)
        self.pixels, self.inks = (
            tuple(IndexedBytes(bf, [0] * self.view_width) for _ in range(self.view_height))
            for _ in range(2)
        )
        return scratch

    def tile_columns(self):
        return IndexedBytes(self.bf, [0] * self.view_width)

    def column_tile(self, tiles, column):
        return tiles.base + 4 * column

    def layer_addresses(self, col):
        return tuple(range(col + 7, col + 12))

    def copy_ray_distance(self, source, destination):
        self.bf.copy(source, destination)

    def clear_layer_address(self, address):
        self.bf.clear(address)

    def pixel(self, row, column):
        return self.pixels[row].base + 4 * column

    def sample_layers(self, position, active, surface, sprite, layer, distance, speed, x_first):
        bf = self.bf
        wall, entity_tile, _, sprite_distance, sprite_speed = layer[:5]
        with bf.scratch(2) as terrain:
            occupant = terrain + 1
            self.maze.read(position, terrain)
            for value in b"#DX":
                with bf.equal(terrain, value):
                    bf.copy(terrain, surface)
                    bf.copy(position, wall)
                    bf.clear(active)
            with bf.nonzero(active):
                with bf.zero(sprite):
                    self.visual_enemy_at(position, occupant)
                    for number, kind in enumerate(self.kinds, 1):
                        with bf.equal(occupant, number):
                            self.actor_glyph(number - 1, kind, sprite)
                            self.seen_actor(number - 1, position, occupant)
                    with bf.zero(occupant):
                        with bf.nonzero(terrain):
                            bf.copy(terrain, sprite)
                            self.spot_object(position, terrain)
                        if self.visual_effects:
                            with bf.zero(terrain):
                                self.empty_glyph(position, sprite)
                    with bf.nonzero(sprite):
                        bf.copy(position, entity_tile)
                        self.copy_ray_distance(distance, sprite_distance)
                        bf.copy(speed, sprite_speed)

    def visual_enemy_at(self, position, occupant):
        self.enemy_at(position, occupant)

    def actor_glyph(self, index, kind, sprite):
        self.bf.copy(kind, sprite)

    def seen_actor(self, index, position, occupant):
        self.spot_enemy(index, position)
        self.bf.copy(occupant, self.target)

    def empty_glyph(self, position, sprite):
        """Optional translucent visual effect in an empty tile."""

    def trace_view(self):
        bf = self.bf
        with bf.scratch((14 if self.visual_effects else 13) + self.extra_layer_cells) as col:
            left, ray, correction, wall, sprite, depth = range(col + 1, col + 7)
            layer = self.layer_addresses(col)
            center_target = col + 12
            if self.visual_effects:
                layer += (col + 13,)
            bf.set(left, self.view_width)
            with bf.loop(left):
                bf.copy(self.angle, ray)
                for number, offset in enumerate(self.ray_offsets()):
                    with bf.equal(col, number):
                        bf.add(ray, offset)
                        bf.set(correction, round(SCALE * cos(offset * tau / 256)))
                for address in layer:
                    self.clear_layer_address(address)
                self.angular_ray(ray, correction, wall, sprite, depth, layer=layer)
                with bf.equal(col, self.view_width // 2):
                    bf.copy(self.target, center_target)
                for buffer, value in (
                    (self.ray_surface, wall), (self.ray_band, depth), (self.ray_marker, sprite),
                    (self.wall_tiles, layer[0]), (self.layer_tiles, layer[1]), (self.layer_depths, layer[2]),
                ):
                    buffer.write(col, value)
                if self.visual_effects:
                    self.ray_faces.write(col, layer[5])
                bf.add(col, 1)
                bf.add(left, -1)
            bf.copy(center_target, self.target)

    def spans(self, tiles, slots):
        """Emit a five-column mask coordinate for each run of one tile."""
        bf = self.bf
        tile = lambda column: self.column_tile(tiles, column)
        for column in reversed(range(self.view_width)):
            right = self.right_span + column
            bf.set(right, 1)
            if column + 1 < self.view_width:
                with bf.same(tile(column), tile(column + 1)):
                    bf.add_from(right + 1, right)
        with bf.scratch(5) as offset:
            span, scaled, edge, mask_column = range(offset + 1, offset + 5)
            for column in range(self.view_width):
                if column:
                    bf.add(offset, 1)
                    with bf.scratch() as different:
                        bf.set(different, 1)
                        with bf.same(tile(column), tile(column - 1)):
                            bf.clear(different)
                        with bf.nonzero(different):
                            bf.clear(offset)
                bf.copy(self.right_span + column, span)
                bf.add_from(offset, span)
                bf.set(scaled, 2)
                for _ in range(5):
                    bf.add_from(offset, scaled)
                bf.clear(mask_column)
                bf.clear(edge)
                for _ in range(4):
                    bf.add_from(span, edge)
                    with bf.scratch() as less:
                        self.math.less(scaled, edge, less)
                        with bf.zero(less):
                            bf.add(mask_column, 1)
                bf.copy(mask_column, slots.base + 4 * column)

    def brush(self, mask_column, mask, glyph, color, top, height, *, solid=False):
        bf = self.bf
        # Compile the resampled mask. Runtime selects only the horizontal
        # coordinate; depth selects the vertical interval before this call.
        for x in range(5):
            with bf.equal(mask_column, x):
                for y in range(height):
                    row = top + y
                    filled = mask[(2 * y + 1) * len(mask) // (2 * height)][x] == "#"
                    if filled or solid:
                        self.paint(row, glyph if filled else self.solid_mask_fill, color)

    def paint(self, row, glyph, color):
        self.bf.set(self.column_pixels + row, ord(glyph))
        self.bf.set(self.column_inks + row, color)

    def walls(self, surface, depth, slot):
        bf = self.bf
        for band, radius in enumerate(self.heights()):
            with bf.equal(depth, band):
                for row in range(self.view_height // 2 - radius, self.view_height // 2 + radius + 1):
                    self.paint(row, "W", 2 if band < 2 and row % 3 else 0)
                    if band < 2 and row % 3:
                        with bf.equal(slot, 1 if row % 3 == 1 else 3):
                            bf.set(self.column_inks + row, 0)
                with bf.equal(surface, ord("D")):
                    self.brush(slot, DOOR, "D", 4 if band < 2 else 3,
                               self.view_height // 2 - radius, 2 * radius + 1, solid=True)
                with bf.equal(surface, ord("X")):
                    for row in range(self.view_height // 2 - radius, self.view_height // 2 + radius + 1):
                        self.paint(row, "X", 8)

    def heights(self):
        return tuple(round(radius * (self.view_height // 2) / 5)
                     for radius in (5, 3, 2, 1, 1, 0, 0))

    def sprites(self, sprite, depth, slot):
        bf = self.bf
        center = self.view_height // 2
        with bf.nonzero(sprite):
            for band, radius in enumerate(self.heights()):
                with bf.equal(depth, band):
                    for kind, (glyph, ink, mask) in self.sprite_catalog.items():
                        with bf.equal(sprite, ord(kind)):
                            # Smaller pickups sit on the same ground plane.
                            height = radius + 1 if kind in "ACGKH" else 2 * radius + 1
                            self.brush(slot, mask, glyph, ink if band < 3 else 0,
                                       center + radius + 1 - height, height)

    def draw_view(self):
        bf = self.bf
        self.refresh_heading()
        self.trace_view()
        self.spans(self.wall_tiles, self.wall_slots)
        self.spans(self.layer_tiles, self.layer_slots)
        with bf.scratch(5) as col:
            remaining, surface, depth, slot = range(col + 1, col + 5)
            bf.set(remaining, self.view_width)
            with bf.loop(remaining):
                for row in range(self.view_height):
                    self.background(row)
                if self.visual_effects:
                    self.ray_faces.read(col, self.column_face)
                for kind, depths, slots, compose in (
                    (self.ray_surface, self.ray_band, self.wall_slots, self.walls),
                    (self.ray_marker, self.layer_depths, self.layer_slots, self.sprites),
                ):
                    for buffer, address in ((kind, surface), (depths, depth), (slots, slot)):
                        buffer.read(col, address)
                    compose(surface, depth, slot)
                self.pose_camera()
                for row in range(self.view_height):
                    self.pixels[row].write(col, self.column_pixels + row)
                    self.inks[row].write(col, self.column_inks + row)
                bf.add(col, 1)
                bf.add(remaining, -1)

    def background(self, row):
        self.paint(row, " " if row <= self.view_height // 2 else ".", 1)

    def pose_camera(self):
        """Optional vertical projection adjustment of the finished scene column."""

    def write_view(self, reticle=False):
        bf = self.bf
        # A change of ANSI foreground is emitted only at a material boundary.
        with bf.scratch(7) as previous:
            changed, column, left, ink, glyph, crosshair = range(previous + 1, previous + 7)
            bf.set(previous, 255)
            for row in range(self.view_height):
                bf.literal(b"|")
                bf.clear(column)
                bf.set(left, self.view_width)
                with bf.loop(left):
                    with bf.nonzero(self.color):
                        self.inks[row].read(column, ink)
                        bf.set(changed, 1)
                        with bf.same(ink, previous):
                            bf.clear(changed)
                        with bf.nonzero(changed):
                            for index, code in enumerate(PALETTE):
                                with bf.equal(ink, index):
                                    bf.literal(f"\x1b[{code}m".encode("ascii"))
                            bf.copy(ink, previous)
                    self.pixels[row].read(column, glyph)
                    if reticle and row == self.view_height // 2:
                        with bf.equal(column, self.view_width // 2):
                            bf.set(glyph, ord("+"))
                    bf.output(glyph)
                    bf.add(column, 1)
                    bf.add(left, -1)
                bf.literal(b"|\n")

    def weapon_art(self, weapon, original):
        return (b"  PPPP\n", b"  GGGGGG\n")[weapon]

    def control_note(self):
        super().control_note()
        self.bf.literal(b"View: W wall D door S sentry L stalker T tank C boss X exit\n")


def generate_glyph(levels, fov, profile):
    game = GlyphCampaign(levels, fov, profile)
    game.packet_loop()
    return game.bf.source()
