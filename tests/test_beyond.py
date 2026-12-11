import unittest

from bfdoom.beyond import BeyondCampaign, WORLDS, layout
from bfdoom.beyond_routes import (ARENA_DEFEAT, ARENA_VICTORY, BOUNDARY_APPROACH,
                                  BOUNDARY_DOOR, BOUNDARY_VICTORY)
from bfdoom.realtime_routes import walk
from bfdoom.vm import compile_source
from tests.angular_oracle import cast
from tests.test_realtime import play


def word(tape, at):
    return tape[at] + 256 * tape[at + 1]


class BeyondTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.small = BeyondCampaign((WORLDS["small"],))
        cls.small.packet_loop()
        cls.small_program = compile_source(cls.small.bf.source())
        cls.medium = BeyondCampaign((WORLDS["medium"],))
        cls.medium.packet_loop()
        cls.medium_program = compile_source(cls.medium.bf.source())

    def test_boundary_lab_pickups_door_wall_and_vertical_state(self):
        g = self.small
        _, stopped, _ = play(self.small_program, BOUNDARY_APPROACH)
        self.assertEqual((stopped[g.player.x], stopped[g.player.y]), (2, 12))
        self.assertEqual((stopped[g.reserve], stopped[g.key], stopped[g.z]), (18, 1, 0))
        self.assertEqual(stopped[g.body_height], 9)
        _, opened, _ = play(self.small_program, BOUNDARY_DOOR + walk(1, 32))
        self.assertEqual((opened[g.player.y], opened[g.body_height]), (14, 16))
        self.assertEqual(opened[g.maze.at(13 * 24 + 2)], 0)
        self.assertEqual(opened[g.maze.at(11 * 24 + 2)], 0)
        victory, final, _ = play(self.small_program, BOUNDARY_VICTORY)
        self.assertTrue(victory.endswith(b"VICTORY\n"), (victory[-100:], final[g.left]))

    def test_extended_arena_victory_and_defeat(self):
        g = self.medium
        out, loss, _ = play(self.medium_program, ARENA_DEFEAT)
        self.assertTrue(out.endswith(b"DEFEAT\n"), (out[-100:], loss[g.health], loss[g.player.x]))
        output, tape, _ = play(self.medium_program, ARENA_VICTORY)
        self.assertTrue(output.endswith(b"VICTORY\n"), (output[-120:], tape[g.left],
                                                        tape[g.player.x], tape[g.shell_reserve]))
        self.assertGreater(word(tape, g.x_word), 255)
        self.assertEqual(tape[g.kills], 2)

    def test_third_subcell_segment_and_far_wall_on_large_map(self):
        level = layout(48, 24, (33, 12), ((45, 4, "X"),))
        game = BeyondCampaign((level,))
        game.packet_loop()
        _, tape, _ = play(compile_source(game.bf.source()), walk(1, 255))
        self.assertEqual((tape[game.player.x], tape[game.player.y]), (46, 12))
        self.assertEqual(word(tape, game.x_word), 749)

    def test_dda_distance_and_occlusion_beyond_one_byte(self):
        level = layout(32, 16, (2, 8), ((25, 8, "D"), (4, 9, "K"), (28, 8, "X")),
                       (("T", 26, 8),))
        g = BeyondCampaign((level,))
        bf = g.bf
        with bf.scratch(4) as correction:
            surface, marker, band = correction + 1, correction + 2, correction + 3
            bf.set(correction, 64)
            g.angular_ray(g.angle, correction, surface, marker, band)
            for cell in (surface, marker, band, g.target):
                bf.output(cell)
            bf.set(g.player, 8 * 32 + 24)
            g.spawn_angle(24, 8)
            g.angular_ray(g.angle, correction, surface, marker, band)
            for cell in (surface, marker, band, g.target):
                bf.output(cell)
        output, _, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(output, b"D\0\x08\0D\0\0\0")

    def test_wide_dda_matches_exact_rectangular_geometry(self):
        level = layout(32, 24, (3, 4), ((28, 20, "X"), (26, 4, "D"), (27, 3, "K")),
                       walls=((28, 13, 28, 18),))
        g = BeyondCampaign((level,))
        bf = g.bf
        angles = (0, 11, 32, 53, 64, 72, 96, 127, 128, 160, 192, 220, 224, 255)
        expected = bytearray()
        with bf.scratch(4) as correction:
            surface, marker, band = correction + 1, correction + 2, correction + 3
            bf.set(correction, 64)
            for angle in angles:
                bf.set(g.angle, angle)
                g.angular_ray(g.angle, correction, surface, marker, band)
                for cell in (surface, band, g.target, marker):
                    bf.output(cell)
                expected.extend(cast(level[0], (56, 72), angle, max_depth=8))
        output, _, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(output, expected)
