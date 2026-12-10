import os
import unittest
from math import atan2, cos, pi, tau
from pathlib import Path

from bfdoom.angular import AngularGrid, DIRECTIONS, angle_columns
from bfdoom.angular_game import AngularCampaign
from bfdoom.build import generate
from bfdoom.emitter import Emitter
from bfdoom.engine import GridEngine, tile
from bfdoom.fixed import FixedMath
from bfdoom.routes import VICTORY, DEFEAT
from bfdoom.vm import compile_source, run
from tests.angular_oracle import cast, components

OPEN = (
    "########", "#......#", "#...#..#", "#...DA.#",
    "#......#", "#......#", "#......#", "########",
)


def execute(program, keys=b""):
    inputs = iter(keys)
    output = bytearray()
    tape = run(program, lambda: next(inputs, None), output.append)
    return bytes(output), tape


class Lab(AngularGrid, GridEngine):
    def __init__(self):
        super().__init__(enemy_slots=1)
        scratch = self.allocate_grid()
        self.finish_layout(scratch)
        self.load_terrain(OPEN)
        self.spawn_angle(2, 3)
        self.bf.set(self.player, tile(2, 3))
        position, hp, _ = self.enemies[0]
        for cell, value in ((position, tile(6, 4)), (hp, 2), (self.kinds[0], ord("E"))):
            self.bf.set(cell, value)


class FixedPointTests(unittest.TestCase):
    def test_signed_arithmetic_carry_borrow_and_truncation(self):
        bf = Emitter()
        left, right, out, flag, integer = 0, 2, 4, 6, 7
        bf.cells(8)
        math = FixedMath(bf)
        expected = bytearray()

        def expect_word(raw):
            expected.extend((raw & 255, (raw >> 8) & 255))
            bf.output(out)
            bf.output(out + 1)

        for a, b in ((255, 1), (32767, 1), (-32768, 1), (-385, 640), (123, -23)):
            math.word(left, a)
            math.word(right, b)
            math.copy_word(left, out)
            math.add(out, right)
            expect_word(a + b)
            math.copy_word(left, out)
            math.add(out, right, subtract=True)
            expect_word(a - b)
            math.signed_less(left, right, flag)
            bf.output(flag)
            expected.append(int(a < b))
        for a, b in ((-385, 640), (123, -23), (-32768, 768), (256, -256)):
            math.word(left, a)
            math.word(right, b)
            math.multiply_q8_8(left, right, out)
            expect_word(int(a * b / 256))
            math.to_integer(left, integer)
            bf.output(integer)
            expected.append(int(a / 256) % 256)
        output, _ = execute(compile_source(bf.source()))
        self.assertEqual(output, expected)


class AngularTests(unittest.TestCase):
    def test_trig_precision_and_fov(self):
        for angle, vector in enumerate(DIRECTIONS):
            self.assertEqual(vector, components(angle))
            exact = angle * tau / 256
            error = (atan2(vector[1], vector[0]) - exact + pi) % tau - pi
            self.assertLess(abs(error), 0.012)
        self.assertEqual(angle_columns(60)[8], 0)
        self.assertGreater(angle_columns(100)[-1], angle_columns(60)[-1])
        with self.assertRaisesRegex(ValueError, "field of view"):
            angle_columns(180)

    def test_exact_crossings_all_angles_and_projection(self):
        def projection_program(compact):
            game = Lab()
            game.compact_residue = compact
            bf = game.bf
            with bf.scratch(5) as active:
                correction, surface, marker, band = range(active + 1, active + 5)
                bf.go(active)
                bf.emit(",")
                with bf.loop(active):
                    for address in (game.angle, game.x, game.y, correction):
                        bf.go(address)
                        bf.emit(",")
                    game.coordinate_tile(game.x, game.y, game.player)
                    game.angular_ray(game.angle, correction, surface, marker, band)
                    for address in (surface, band, game.target, marker):
                        bf.output(address)
                    bf.go(active)
                    bf.emit(",")
            return bf.source()

        baseline = projection_program(False)
        compact = projection_program(True)
        requests = [(angle, 40, 56, 64) for angle in range(256)]
        requests.extend(((32, 48, 48, 56), (160, 48, 48, 56), (0, 40, 56, 56),
                         (64, 48, 56, 59), (224, 56, 56, 62)))

        def encode(items):
            return bytes(value for angle, x, y, correction in items
                         for value in (1, angle, x, y, correction))

        def expected(items):
            return bytes(value for angle, x, y, correction in items
                         for value in cast(OPEN, (x, y), angle, correction, {(6, 4): (1, "E")}))
        for source in (baseline, compact):
            self.assertEqual(execute(compile_source(source), encode(requests))[0], expected(requests))
        subset = requests[::64] + requests[-5:]
        for source in (baseline, compact):
            self.assertEqual(execute(compile_source(source, optimize=False), encode(subset))[0],
                             expected(subset))

        viewport = Lab()
        viewport.bf.set(viewport.angle, 22)
        viewport.draw_view()
        for address in range(viewport.screen, viewport.screen + 187):
            viewport.bf.output(address)
        pixels, _ = execute(compile_source(viewport.bf.source()))
        expected_columns = []
        for column in range(-8, 9):
            offset = round(column * 60 * 256 / (16 * 360))
            correction = round(64 * cos(offset * tau / 256))
            surface, band, _, marker = cast(OPEN, (40, 56), (22 + offset) % 256,
                                            correction, {(6, 4): (1, "E")})
            radius = (5, 3, 2, 1, 1, 0, 0)[band]
            ink = b"@#*+=-:"[band] if surface == ord("#") else surface
            pixels_in_column = bytearray(b"      .....")
            pixels_in_column[5 - radius:6 + radius] = bytes([ink]) * (1 + 2 * radius)
            if marker:
                pixels_in_column[6] = marker
            expected_columns.append(pixels_in_column)
        self.assertEqual(pixels, bytes(pixel for row in zip(*expected_columns) for pixel in row))

    def test_turn_wrap_and_diagonal_wall_sliding(self):
        lab = Lab()
        bf = lab.bf
        lab.rotate(-1)
        bf.output(lab.angle)
        for _ in range(32):
            lab.rotate(1)
        bf.output(lab.angle)
        lab.fine_rotate(8)
        bf.output(lab.angle)
        bf.set(lab.angle, 32)
        bf.set(lab.x, 61)
        bf.set(lab.y, 56)
        lab.coordinate_tile(lab.x, lab.y, lab.player)
        lab.move_angular(0, False, lambda _: None)
        bf.output(lab.x)
        bf.output(lab.y)
        with bf.scratch(3) as vector:
            remainder, cumulative = vector + 1, vector + 2
            for _ in range(8):
                bf.set(vector, 45)
                lab.motion_delta(vector, remainder)
                bf.add_from(vector, cumulative)
            bf.output(cumulative)
            bf.output(remainder)
        output, _ = execute(compile_source(bf.source()))
        self.assertEqual(output, bytes((248, 248, 0, 61, 61, 45, 0)))

    def test_arbitrary_angle_damage_direction(self):
        lab = Lab()
        bf = lab.bf
        with bf.scratch(2) as attacker:
            result = attacker + 1
            bf.set(lab.x, 56)
            bf.set(lab.y, 56)
            for angle in (32, 96, 160, 224, 20):
                bf.set(lab.angle, angle)
                for x, y in ((4, 3), (3, 4), (2, 3), (3, 2)):
                    bf.set(attacker, tile(x, y))
                    lab.relative_direction(attacker, result)
                    bf.output(result)
            bf.set(lab.angle, 32)
            bf.set(lab.y, 57)
            bf.set(attacker, tile(4, 3))
            lab.relative_direction(attacker, result)
            bf.output(result)
        expected = []
        for angle in (32, 96, 160, 224, 20):
            vx, vy = components(angle)
            for x, y in ((4, 3), (3, 4), (2, 3), (3, 2)):
                dx, dy = x - 3, y - 3
                front, right = dx * vx + dy * vy, dy * vx - dx * vy
                expected.append((1 if front >= 0 else 3) if abs(front) >= abs(right)
                                else (2 if right >= 0 else 4))
        expected.append(4)  # A one-unit south shift breaks the 45-degree front/left tie.
        self.assertEqual(execute(compile_source(bf.source()))[0], bytes(expected))

    def test_demo_and_angular_pickup(self):
        source = generate("angular-demo")
        output, _ = execute(compile_source(source), b"aa" + b"w" * 5 + b"dd")
        self.assertTrue(output.endswith(b"DEMO COMPLETE\n"))
        game = AngularCampaign()
        game.turn_loop()
        program = compile_source(game.bf.source())
        _, tape = execute(program, b"ffddd")
        self.assertEqual(tape[game.reserve], 18)
        self.assertEqual(tape[game.left], 1)

    def test_complete_angular_campaign_routes(self):
        source = Path("doom.bf").read_bytes()
        self.assertEqual(source, generate())
        program = compile_source(source)
        layout = AngularCampaign()
        plain = (compile_source(source, optimize=False)
                 if os.environ.get("BFDOOM_FULL_ANGULAR_EQUIVALENCE") == "1" else None)
        for route, ending, frames in ((VICTORY, b"VICTORY", 75), (DEFEAT, b"DEFEAT", 60)):
            with self.subTest(ending=ending):
                output, tape = execute(program, route)
                self.assertEqual(tape[layout.level], 3)
                self.assertEqual(output.count(12), frames)
                self.assertTrue(output.endswith(ending + b"\n"))
                if plain is not None:
                    self.assertEqual(execute(plain, route), (output, tape))
