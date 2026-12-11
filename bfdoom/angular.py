"""A configurable angular DDA emitted as Brainfuck.

Coordinates use Q4.4 bytes on the active 8x8 grid; directions are Q0.6
magnitudes plus signs. DDA boundary order is exact for those quantized inputs.
"""

from math import cos, sin, tau

from .emitter import IndexedBytes
from .engine import HEIGHT, SLOPES
from .fixed import FixedMath

UNIT = 16
SCALE = 64
RADIUS = 2
ANGLE_STEP = 8
DIRECTIONS = tuple(
    (round(SCALE * cos(angle * tau / 256)), round(SCALE * sin(angle * tau / 256)))
    for angle in range(256)
)


def angle_columns(fov):
    if not 20 <= fov <= 110:
        raise ValueError("horizontal field of view must be between 20 and 110 degrees")
    return tuple(round(column * fov * 256 / (16 * 360)) for column in SLOPES)


class AngularGrid:
    """Mixin using the GridEngine interfaces for terrain, entities and ink."""

    fov = 60
    compact_residue = False
    depth_boundaries = 6
    project_aim = True

    def allocate_grid(self):
        bf = self.bf
        self.angle, self.x, self.y, self.x_error, self.y_error = (bf.cells() for _ in range(5))
        self.math = FixedMath(bf)
        scratch = super().allocate_grid()
        self.ray_surface = IndexedBytes(bf, [0] * self.view_width)
        self.ray_band = IndexedBytes(bf, [0] * self.view_width)
        self.ray_marker = IndexedBytes(bf, [0] * self.view_width)
        return scratch

    def spawn_angle(self, x, y):
        self.bf.set(self.angle, 0)
        self.bf.set(self.x, x * UNIT + UNIT // 2)
        self.bf.set(self.y, y * UNIT + UNIT // 2)
        self.bf.clear(self.x_error)
        self.bf.clear(self.y_error)

    def lookup(self, angle, fields, *, movement=False):
        bf = self.bf
        with bf.scratch(2) as high:
            low = high + 1
            self.math.split(angle, 16, high, low)
            for group in range(16):
                with bf.equal(high, group):
                    for index in range(16):
                        dx, dy = DIRECTIONS[16 * group + index]
                        if movement:
                            values = (dx, dy)
                        else:
                            values = (abs(dx), abs(dy), int(dx < 0), int(dy < 0))
                        with bf.equal(low, index):
                            for cell, value in zip(fields, values):
                                bf.set(cell, value)

    def refresh_heading(self):
        bf = self.bf
        with bf.scratch(3) as rounded:
            quadrant, remainder = rounded + 1, rounded + 2
            bf.copy(self.angle, rounded)
            bf.add(rounded, 32)
            self.math.split(rounded, 64, quadrant, remainder)
            bf.copy(quadrant, self.facing)
            bf.add(self.facing, 1)
            with bf.equal(self.facing, 4):
                bf.clear(self.facing)
        super().orientation()

    def heading(self, glyphs):
        super().heading(glyphs)
        bf = self.bf
        with bf.scratch(4) as hundreds:
            rest, ten, padded = range(hundreds + 1, hundreds + 4)
            bf.literal(b"  ANGLE ")
            self.math.split(self.angle, 100, hundreds, rest)
            with bf.nonzero(hundreds):
                self.number(hundreds)
                bf.set(ten, 10)
                self.math.less(rest, ten, padded)
                with bf.nonzero(padded):
                    bf.literal(b"0")
            self.number(rest)

    def rotate(self, delta):
        self.bf.add(self.angle, delta * ANGLE_STEP)

    def fine_rotate(self, delta):
        self.bf.add(self.angle, delta)

    def coordinate_tile(self, x, y, position):
        bf = self.bf
        with bf.scratch(3) as column:
            row, fraction = column + 1, column + 2
            self.math.split(x, UNIT, column, fraction)
            self.math.split(y, UNIT, row, fraction)
            bf.copy(column, position)
            with bf.loop(row):
                bf.add(row, -1)
                bf.add(position, self.world_width)

    def free_position(self, x, y, blocked):
        bf = self.bf
        bf.clear(blocked)
        with bf.scratch(5) as xx:
            yy, pos, terrain, hit = range(xx + 1, xx + 5)
            for dx, dy in ((-RADIUS, -RADIUS), (RADIUS, -RADIUS),
                           (-RADIUS, RADIUS), (RADIUS, RADIUS)):
                with bf.zero(blocked):
                    bf.copy(x, xx)
                    bf.copy(y, yy)
                    bf.add(xx, dx)
                    bf.add(yy, dy)
                    self.coordinate_tile(xx, yy, pos)
                    self.maze.read(pos, terrain)
                    self.blocked(terrain, blocked)
                    self.enemy_at(pos, hit)
                    with bf.nonzero(hit):
                        bf.set(blocked, 1)

    def move_angular(self, offset, reverse, on_enter):
        bf = self.bf
        with bf.scratch(7) as angle:
            dx, dy, candidate, blocked, origin, terrain = range(angle + 1, angle + 7)
            bf.copy(self.angle, angle)
            bf.add(angle, offset + (128 if reverse else 0))
            self.move_heading(angle, dx, on_enter)

    def move_heading(self, angle, dx, on_enter, divisor=8):
        bf = self.bf
        dy, candidate, blocked, origin, terrain = range(dx + 1, dx + 6)
        self.lookup(angle, (dx, dy), movement=True)
        bf.copy(self.player, origin)
        for coordinate, remainder, delta, x_axis in (
            (self.x, self.x_error, dx, True), (self.y, self.y_error, dy, False),
        ):
            self.motion_delta(delta, remainder, divisor)
            bf.copy(coordinate, candidate)
            bf.add_from(delta, candidate)
            self.free_position(candidate if x_axis else self.x,
                               self.y if x_axis else candidate, blocked)
            with bf.zero(blocked):
                bf.copy(candidate, coordinate)
            with bf.nonzero(blocked):
                bf.clear(remainder)
        self.coordinate_tile(self.x, self.y, self.player)
        with bf.scratch() as changed:
            bf.set(changed, 1)
            with bf.same(origin, self.player):
                bf.clear(changed)
            with bf.nonzero(changed):
                self.maze.read(self.player, terrain)
                on_enter(terrain)

    def motion_delta(self, vector, remainder, divisor=8):
        bf = self.bf
        with bf.scratch(3) as magnitude:
            negative, fraction = magnitude + 1, magnitude + 2
            bf.add_from(remainder, vector)
            self.math.signed_byte(vector, magnitude, negative)
            self.math.split(magnitude, divisor, vector, fraction)
            bf.copy(fraction, remainder)
            with bf.nonzero(negative):
                bf.copy(vector, magnitude)
                bf.clear(vector)
                bf.clear(remainder)
                for source, target in ((magnitude, vector), (fraction, remainder)):
                    with bf.loop(source):
                        bf.add(source, -1)
                        bf.add(target, -1)

    def gap(self, coordinate, negative, result):
        bf = self.bf
        with bf.scratch(2) as integer:
            fraction = integer + 1
            self.math.split(coordinate, UNIT, integer, fraction)
            bf.copy(fraction, result)
            with bf.zero(negative):
                bf.set(result, UNIT)
                with bf.loop(fraction):
                    bf.add(fraction, -1)
                    bf.add(result, -1)

    def ray_offsets(self):
        return angle_columns(self.fov)

    def projection_band(self, distance, speed, correction, result):
        """Compare a runtime hit distance to perpendicular-depth boundaries.

        A boundary is floor(n * UNIT * speed / cos(offset)) in quantized
        direction units. Build-time tables store coefficients only.
        """
        bf = self.bf
        count = self.depth_boundaries
        with bf.scratch(count + 4) as limits:
            high, low, keep, deeper = range(limits + count, limits + count + 4)
            self.math.split(speed, 8, high, low)
            corrections = sorted({round(SCALE * cos(offset * tau / 256))
                                  for offset in self.ray_offsets()})
            for cosine in corrections:
                with bf.equal(correction, cosine):
                    for group in range(9):
                        with bf.equal(high, group):
                            for index in range(8 if group < 8 else 1):
                                with bf.equal(low, index):
                                    rate = group * 8 + index
                                    for band in range(count):
                                        threshold = (band + 1) * UNIT * rate // cosine
                                        bf.set(limits + band, min(255, threshold))
            bf.clear(result)
            bf.set(keep, 1)
            for band in range(count):
                with bf.nonzero(keep):
                    self.math.less(limits + band, distance, deeper)
                    with bf.zero(deeper):
                        bf.clear(keep)
                    with bf.nonzero(deeper):
                        bf.add(result, 1)

    def gap_product(self, gap, speed, high, low):
        """Multiply into radix-16 limbs without propagating a byte per unit."""
        bf = self.bf
        with bf.scratch(5) as whole:
            fraction, remaining, ceiling, carry = range(whole + 1, whole + 5)
            self.math.split(speed, 16, whole, fraction)
            bf.copy(gap, remaining)
            bf.set(ceiling, 15)
            bf.clear(high)
            bf.clear(low)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                bf.add_from(whole, high)
                bf.add_from(fraction, low)
                self.math.less(ceiling, low, carry)
                with bf.nonzero(carry):
                    bf.add(low, -16)
                    bf.add(high, 1)

    def initial_residue(self, dx, dy, vx, vy, error, temp, upper, lower):
        bf = self.bf
        math = self.math
        if not self.compact_residue:
            math.mul_bytes(dx, vy, error)
            math.mul_bytes(dy, vx, temp)
            math.add(error, temp, subtract=True)
            math.split(error, 16, upper, lower)
            with bf.loop(error + 1):
                bf.add(error + 1, -1)
                bf.add(upper, 16)
            return

        self.gap_product(dx, vy, upper, lower)
        self.gap_product(dy, vx, temp + 1, temp)
        with bf.scratch() as borrow:
            math.less(lower, temp, borrow)
            with bf.loop(temp):
                bf.add(temp, -1)
                bf.add(lower, -1)
            with bf.loop(temp + 1):
                bf.add(temp + 1, -1)
                bf.add(upper, -1)
            with bf.nonzero(borrow):
                bf.add(lower, 16)
                bf.add(upper, -1)

    extra_ray_cells = 0

    def ray_distance(self, first, extra):
        return first

    def advance_distance(self, gap, distance):
        self.bf.copy(gap, distance)
        self.bf.add(gap, UNIT)

    def step_ray(self, position, direction, step, stride):
        bf = self.bf
        bf.set(step, stride)
        with bf.nonzero(direction):
            bf.set(step, -stride)
        bf.add_from(step, position)

    def melee_range(self, distance, speed):
        bf = self.bf
        with bf.scratch(3) as limit:
            fraction, outside = limit + 1, limit + 2
            self.math.split(speed, 2, limit, fraction)
            self.math.less(limit, distance, outside)
            with bf.nonzero(outside):
                bf.clear(self.target)

    def ray_hit(self, distance, speed):
        """Optional narrow-phase test on the first center-ray candidate."""

    def angular_ray(self, angle, correction, surface, marker, band, *, layer=None, melee=False):
        bf = self.bf
        math = self.math
        with bf.scratch(19 + self.extra_ray_cells) as vx:
            vy, nx, ny, dx, dy = range(vx + 1, vx + 6)
            error, temp = vx + 6, vx + 8
            upper, lower, sign_limit, position, active, x_first, speed, distance, step = range(vx + 10, vx + 19)
            position = self.position_cell(position, vx + 19)
            self.lookup(angle, (vx, vy, nx, ny))
            self.gap(self.x, nx, dx)
            self.gap(self.y, ny, dy)
            self.initial_residue(dx, dy, vx, vy, error, temp, upper, lower)
            dx = self.ray_distance(dx, vx + 20)
            dy = self.ray_distance(dy, vx + 21)
            distance = self.ray_distance(distance, vx + 22)
            bf.add(upper, 128)
            bf.set(sign_limit, 128)
            bf.copy(self.player, position)
            bf.set(active, 1)
            bf.clear(surface)
            bf.clear(marker)
            bf.clear(self.target)
            with bf.loop(active):
                math.less(upper, sign_limit, x_first)
                with bf.equal(upper, 128):
                    with bf.zero(lower):
                        bf.set(x_first, 1)
                with bf.zero(vy):
                    bf.set(x_first, 1)
                with bf.zero(vx):
                    bf.clear(x_first)
                with bf.zero(x_first):
                    bf.copy(vy, speed)
                    self.advance_distance(dy, distance)
                    with bf.scratch() as remove:
                        bf.copy(vx, remove)
                        with bf.loop(remove):
                            bf.add(remove, -1)
                            bf.add(upper, -1)
                    self.step_ray(position, ny, step, self.world_width)
                with bf.nonzero(x_first):
                    bf.copy(vx, speed)
                    self.advance_distance(dx, distance)
                    bf.add_from(vy, upper)
                    self.step_ray(position, nx, step, 1)
                if layer is None:
                    self.sample(position, active, surface, marker, center=True)
                else:
                    self.sample_layers(position, active, surface, marker, layer, distance, speed, x_first)
            if melee:
                self.melee_range(distance, speed)
            else:
                if layer is None:
                    self.ray_hit(distance, speed)
                if layer is not None or self.project_aim:
                    self.projection_band(distance, speed, correction, band)
            if layer is not None:
                with bf.nonzero(marker):
                    self.projection_band(layer[3], layer[4], correction, layer[2])

    def draw_view(self):
        bf = self.bf
        self.refresh_heading()
        for row in range(HEIGHT):
            for column in range(17):
                bf.set(self.pixel(row, column), ord(" " if row <= HEIGHT // 2 else "."))
        with bf.scratch(8) as col:
            more, ray, correction, hit, marker, depth, central = range(col + 1, col + 8)
            bf.set(more, 17)
            with bf.loop(more):
                bf.copy(self.angle, ray)
                for number, offset in enumerate(angle_columns(self.fov)):
                    with bf.equal(col, number):
                        bf.add(ray, offset)
                        bf.set(correction, round(SCALE * cos(offset * tau / 256)))
                self.angular_ray(ray, correction, hit, marker, depth)
                with bf.equal(col, 8):
                    bf.copy(self.target, central)
                self.ray_surface.write(col, hit)
                self.ray_band.write(col, depth)
                self.ray_marker.write(col, marker)
                bf.add(col, 1)
                bf.add(more, -1)
            bf.copy(central, self.target)
        for column in range(17):
            surface = self.ray_surface.base + 4 * column
            depth = self.ray_band.base + 4 * column
            marker = self.ray_marker.base + 4 * column
            for level, (radius, glyph) in enumerate(zip((5, 3, 2, 1, 1, 0, 0), b"@#*+=-:")):
                with bf.equal(depth, level):
                    with bf.scratch() as ink:
                        bf.set(ink, glyph)
                        self.surface_ink(surface, ink)
                        for row in range(HEIGHT // 2 - radius, HEIGHT // 2 + radius + 1):
                            bf.copy(ink, self.pixel(row, column))
            self.marker(marker, column)
    def signed_product_add(self, target, a, b, sign_a, sign_b, reverse=False):
        bf = self.bf
        math = self.math
        with bf.scratch(3) as product:
            negative = product + 2
            math.mul_bytes(a, b, product)
            bf.set(negative, 0 if reverse else 1)
            with bf.same(sign_a, sign_b):
                bf.set(negative, 1 if reverse else 0)
            with bf.zero(negative):
                math.add(target, product)
            with bf.nonzero(negative):
                math.add(target, product, subtract=True)

    def relative_direction(self, attacker, result):
        """Project the real subcell attacker displacement onto view axes."""
        bf = self.bf
        math = self.math
        with bf.scratch(23) as x:
            y, dx, dy, nx, ny, vx, vy, sx, sy = range(x + 1, x + 10)
            forward, right = x + 10, x + 12
            abs_forward, abs_right = x + 14, x + 16
            sign_forward, sign_right, side, raw, count = range(x + 18, x + 23)
            self.coordinates(attacker, x, y)
            for value, origin, magnitude, negative in (
                (x, self.x, dx, nx), (y, self.y, dy, ny),
            ):
                bf.set(raw, UNIT // 2)
                with bf.loop(value):
                    bf.add(value, -1)
                    bf.add(raw, UNIT)
                bf.copy(origin, count)
                with bf.loop(count):
                    bf.add(count, -1)
                    bf.add(raw, -1)
                math.signed_byte(raw, magnitude, negative)
            self.lookup(self.angle, (vx, vy, sx, sy))
            self.signed_product_add(forward, dx, vx, nx, sx)
            self.signed_product_add(forward, dy, vy, ny, sy)
            self.signed_product_add(right, dy, vx, ny, sx)
            self.signed_product_add(right, dx, vy, nx, sy, reverse=True)
            math.signed_magnitude(forward, abs_forward, sign_forward)
            math.signed_magnitude(right, abs_right, sign_right)
            math.less_word(abs_forward, abs_right, side)
            with bf.zero(side):
                bf.set(result, 1)
                with bf.nonzero(sign_forward):
                    bf.set(result, 3)
            with bf.nonzero(side):
                bf.set(result, 2)
                with bf.nonzero(sign_right):
                    bf.set(result, 4)
