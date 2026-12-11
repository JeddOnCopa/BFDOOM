"""Perspective & Scale. Python constructs constants and emits Brainfuck."""

from math import atan, ceil, cos, degrees, floor, radians, tan

from .angular import SCALE, UNIT
from .beyond import BeyondCampaign, layout
from .glyph import DOOR
from .visual import SCENARIOS, VisualCampaign


FOVS = (60, 75, 90, 100, 110)
DEFAULT_FOV = 90
RAY_COUNT = 33
VIEW_ASPECT = 320 / 188
NEAR = 0.25
DEPTH_EDGES = (0.375, 0.5, 0.625, 0.75, 1, 1.25, 1.5, 1.75, 2, 2.5,
               3, 3.75, 4.75, 6, 8, 12, 20, 32)
EYES = (7, 12, 20, 28, 36)
EYE_THRESHOLDS = (10, 16, 24, 32)


def depth_samples():
    # A harmonic midpoint bounds the screen-scale error symmetrically.
    edges = (NEAR, *DEPTH_EDGES, 48)
    return (NEAR, *(2 * a * b / (a + b) for a, b in zip(edges[1:], edges[2:])))


def projected_rows(rows, focal, depth, eye, height):
    """Return the raw row interval; clipping must preserve mask coordinates."""
    scale = focal / max(NEAR, depth)
    center = rows / 2
    top = floor(center + (eye - height) * scale)
    end = ceil(center + eye * scale)
    return top, end


def validate_fov(fov):
    if fov not in FOVS:
        raise ValueError("Perspective FOV must be 60, 75, 90, 100 or 110 degrees")


def focal_length(width, fov):
    validate_fov(fov)
    return width / (2 * tan(radians(fov) / 2))


def vertical_fov(fov, aspect=VIEW_ASPECT):
    return degrees(2 * atan(1 / (2 * focal_length(1, fov) * aspect)))


def plane_angles(width, fov):
    focus = focal_length(width, fov)
    return tuple(round(atan((column + 0.5 - width / 2) / focus) * 128 / radians(180))
                 for column in range(width))


LAB = layout(32, 32, (4, 16),
             ((7, 16, "A"), (14, 13, "K"), (18, 16, "D"), (9, 17, "G"),
              (11, 17, "C"), (28, 16, "X")),
             (("E", 9, 15), ("S", 12, 17), ("Z", 22, 16)),
             ((13, 8, 13, 12), (13, 19, 13, 25), (18, 10, 18, 15),
              (18, 17, 18, 23), (25, 12, 25, 15), (25, 17, 25, 20)))


class PerspectiveCampaign(VisualCampaign):
    project_aim = False
    scratch_capacity = 136

    def __init__(self, levels, fov=DEFAULT_FOV):
        validate_fov(fov)
        BeyondCampaign.__init__(self, levels, fov)

    def camera_offsets(self, fov):
        self.focal_rows = focal_length(self.view_height * VIEW_ASPECT, fov)
        self.samples = depth_samples()
        return plane_angles(self.view_width, fov)

    def allocate_grid(self):
        self.visual_eye = self.bf.cells()
        self.pitch_rows = self.bf.cells()
        self.pitch_down = self.bf.cells()
        return super().allocate_grid()

    def draw_view(self):
        bf = self.bf
        with bf.scratch(3) as magnitude:
            limit, above = magnitude + 1, magnitude + 2
            self.pitch_parts(magnitude, self.pitch_down)
            for value in range(9):
                with bf.equal(magnitude, value):
                    bf.set(self.pitch_rows, round(self.focal_rows * value / 8))
            bf.clear(self.visual_eye)
            for threshold in EYE_THRESHOLDS:
                bf.set(limit, threshold - 1)
                self.math.less(limit, self.camera_height, above)
                with bf.nonzero(above):
                    bf.add(self.visual_eye, 1)
        super().draw_view()

    def pose_camera(self):
        bf = self.bf
        with bf.scratch() as shift:
            bf.copy(self.pitch_rows, shift)
            with bf.zero(self.pitch_down):
                with bf.loop(shift):
                    bf.add(shift, -1)
                    self.shift_column(1)
            with bf.nonzero(self.pitch_down):
                with bf.loop(shift):
                    bf.add(shift, -1)
                    self.shift_column(-1)

    def projection_band(self, distance, speed, correction, result):
        bf = self.bf
        count = len(DEPTH_EDGES)
        with bf.scratch(2 * count + 7) as limits:
            group, index, gap, steps, above, active, lo_higher = range(limits + 2 * count, limits + 2 * count + 7)
            self.math.split(speed, 8, group, index)
            corrections = sorted({round(SCALE * cos(radians(angle * 360 / 256)))
                                  for angle in self.ray_offsets()})
            for cosine in corrections:
                with bf.equal(correction, cosine):
                    for block in range(9):
                        with bf.equal(group, block):
                            for item in range(8 if block < 8 else 1):
                                with bf.equal(index, item):
                                    rate = block * 8 + item
                                    for band, boundary in enumerate(DEPTH_EDGES):
                                        high, low = divmod(floor(boundary * UNIT * rate / cosine), UNIT)
                                        bf.set(limits + 2 * band, low)
                                        bf.set(limits + 2 * band + 1, high)
            bf.copy(distance[0], gap)
            bf.copy(distance[1], steps)
            with bf.equal(gap, UNIT):
                bf.clear(gap)
                bf.add(steps, 1)
            bf.clear(result)
            bf.set(active, 1)
            for band in range(count):
                low, high = limits + 2 * band, limits + 2 * band + 1
                with bf.nonzero(active):
                    self.math.less(high, steps, above)
                    with bf.same(high, steps):
                        self.math.less(low, gap, lo_higher)
                        bf.copy(lo_higher, above)
                    with bf.zero(above):
                        bf.clear(active)
                    with bf.nonzero(above):
                        bf.add(result, 1)

    def spans_for_height(self, band, height):
        for mode, eye in enumerate(EYES):
            yield mode, projected_rows(self.view_height, self.focal_rows, self.samples[band],
                                       eye / UNIT, height)

    def clipped_brush(self, slot, mask, glyph, ink, top, end, solid=False):
        first, last = max(0, top), min(self.view_height, end)
        if first >= last:
            return
        for x in range(5):
            with self.bf.equal(slot, x):
                for row in range(first, last):
                    source = (2 * (row - top) + 1) * len(mask) // (2 * (end - top))
                    filled = mask[source][x] == "#"
                    if filled or solid:
                        self.paint(row, glyph if filled else self.solid_mask_fill, ink)

    def walls(self, surface, depth, slot):
        bf = self.bf
        for band in range(len(self.samples)):
            with bf.equal(depth, band):
                with bf.equal(surface, ord("#")):
                    glyph, ink = ("W", 2) if band < 9 else ("V" if band < 13 else "W", 0)
                    for mode, (top, end) in self.spans_for_height(band, 1.5):
                        with bf.equal(self.visual_eye, mode):
                            for row in range(max(0, top), min(self.view_height, end)):
                                self.paint(row, glyph, ink)
                                if band < 13:
                                    with bf.nonzero(self.column_face):
                                        bf.set(self.column_inks + row, 2)
                with bf.equal(surface, ord("D")):
                    for mode, (top, end) in self.spans_for_height(band, 1.2):
                        with bf.equal(self.visual_eye, mode):
                            self.clipped_brush(slot, DOOR, "D", 4, top, end, solid=True)
                with bf.equal(surface, ord("X")):
                    for mode, (top, end) in self.spans_for_height(band, 1.2):
                        with bf.equal(self.visual_eye, mode):
                            for row in range(max(0, top), min(self.view_height, end)):
                                self.paint(row, "X", 8)

    def sprites(self, sprite, depth, slot):
        bf = self.bf
        with bf.nonzero(sprite):
            for band in range(len(self.samples)):
                with bf.equal(depth, band):
                    for kind, (glyph, ink, mask) in self.sprite_catalog.items():
                        with bf.equal(sprite, ord(kind)):
                            height = (0.30 if kind in "ACGHK" else
                                      1.5 if glyph == "C" else 1.2 if glyph == "o" else 0.95)
                            for mode, (top, end) in self.spans_for_height(band, height):
                                with bf.equal(self.visual_eye, mode):
                                    self.clipped_brush(slot, mask, glyph, ink if band < 14 else 0, top, end)


def generate_perspective(mode="hybrid", scenario="sandbox", fov=DEFAULT_FOV):
    validate_fov(fov)
    levels = (LAB,) if scenario == "lab" else SCENARIOS[scenario]
    game = BeyondCampaign(levels) if mode == "classic" else PerspectiveCampaign(levels, fov)
    game.packet_loop()
    return game.bf.source()
