import math
import unittest

from bfdoom.beyond import layout
from bfdoom.combat_routes import MISS_VICTORY
from bfdoom.expansion_routes import DEFEAT
from bfdoom.perspective import (DEPTH_EDGES, FOVS, LAB, PerspectiveCampaign,
                                focal_length, plane_angles, projected_rows, vertical_fov)
from bfdoom.visual import SCENARIOS
from bfdoom.vm import compile_source
from tests.test_realtime import play


class LensTests(unittest.TestCase):
    def test_lens_and_effective_aspect(self):
        self.assertAlmostEqual(focal_length(320, 90), 160)
        self.assertAlmostEqual(vertical_fov(90, 16 / 10), 64.0107664)
        self.assertAlmostEqual(vertical_fov(90, 16 / 9), 58.7155071)
        for fov in FOVS:
            angles = plane_angles(33, fov)
            self.assertEqual(angles, tuple(-angle for angle in reversed(angles)))
            self.assertEqual(angles[16], 0)
            for ray, angle in enumerate(angles):
                expected = math.degrees(math.atan((2 * (ray + 0.5) / 33 - 1)
                                                 * math.tan(math.radians(fov / 2))))
                self.assertLessEqual(abs(expected - angle * 360 / 256), 360 / 512)

    def test_invalid_fov(self):
        for fov in (0, 59, 91, 111, 120, 255):
            with self.assertRaises(ValueError):
                plane_angles(33, fov)

    def test_near_plane_scale_floor_alignment_and_view_aspect(self):
        focus = 320 / (2 * math.tan(math.pi / 4)) * 21 / 188
        self.assertEqual(projected_rows(21, focus, 0, .75, .95),
                         projected_rows(21, focus, .25, .75, .95))
        for depth in (1, 2, 4, 12):
            common = projected_rows(21, focus, depth, .75, .95)
            boss = projected_rows(21, focus, depth, .75, 1.5)
            self.assertEqual(common[1], boss[1])
            self.assertLessEqual(boss[0], common[0])
            self.assertLess(abs((common[1] - common[0]) - focus * .95 / depth), 2)
        standing = projected_rows(21, focus, 3, .75, 1.5)
        crouched = projected_rows(21, focus, 3, 7 / 16, 1.5)
        self.assertLess(crouched[1], standing[1])


class PerspectiveTapeTests(unittest.TestCase):
    def test_perpendicular_distance_and_word_boundaries(self):
        game = PerspectiveCampaign((LAB,), 90)
        bf = game.bf
        expected = bytearray()
        with bf.scratch(5) as gap:
            steps, speed, correction, band = range(gap + 1, gap + 5)
            for heading in (0, game.glyph_offsets[-1]):
                cosine = round(64 * math.cos(heading * math.tau / 256))
                bf.set(correction, cosine)
                for distance, direction in ((0, 64), (16, 64), (32, 45), (255, 60),
                                            (256, 60), (511, 32), (512, 32)):
                    full, remainder = divmod(distance, 16)
                    # The forward DDA can represent exact crossings with a gap of 16.
                    if full and remainder == 0:
                        full, remainder = full - 1, 16
                    bf.set(gap, remainder)
                    bf.set(steps, full)
                    bf.set(speed, direction)
                    game.projection_band((gap, steps), speed, correction, band)
                    bf.output(band)
                    expected.append(sum(distance * cosine > edge * 16 * direction for edge in DEPTH_EDGES))
        actual, _, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(actual, expected)

    def test_flat_wall_and_crouch(self):
        level = layout(16, 16, (4, 8), ((6, 2, "X"),), walls=((8, 1, 8, 14),))
        game = PerspectiveCampaign((level,), 90)
        game.packet_loop()
        raw, _, _ = play(compile_source(game.bf.source()), bytes([133, 137, 2, 128, 1, 133]))
        size = 20 + 33 * 21 * 2 + 16 * 17 + 1
        self.assertEqual(len(raw), size * 2)
        self.assertEqual(raw[:4], b"BFG\x01")
        def bounds(frame, col):
            return [row for row in range(21) if frame[20 + 2 * (row * 33 + col)] in b"WV"]
        center = bounds(raw[:size], 16)
        for col in (7, 10, 13, 19, 22, 25):
            edge = bounds(raw[:size], col)
            self.assertLessEqual(abs(edge[0] - center[0]), 1)
            self.assertLessEqual(abs(edge[-1] - center[-1]), 1)
        self.assertLess(bounds(raw[size:], 16)[-1], center[-1])

    def test_wide_campaign_replays_preserve_endings(self):
        game = PerspectiveCampaign(SCENARIOS["campaign"], 90)
        game.packet_loop()
        program = compile_source(game.bf.source())
        for replay, ending in ((MISS_VICTORY, b"VICTORY\n"), (DEFEAT, b"DEFEAT\n")):
            output, tape, _ = play(program, replay)
            self.assertTrue(output.endswith(ending))
            self.assertEqual(tape[game.level], 3)
