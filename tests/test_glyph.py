import re
import unittest

from bfdoom.angular import angle_columns
from bfdoom.build import generate
from bfdoom.emitter import Emitter
from bfdoom.glyph import GlyphCampaign, PROFILES
from bfdoom.realtime_routes import DEFEAT, VICTORY
from bfdoom.vm import compile_source
from tests.test_realtime import play


ROOM = ("########", "#......#", "#......#", "#......#",
        "#......#", "#......#", "#.....X#", "########")


def room_at(row=ROOM[3], kind="E"):
    return (ROOM[:3] + (row,) + ROOM[4:], (1, 3), ((kind, 5, 3),))


def viewport(frame):
    plain = re.sub(rb"\x1b\[[\d;]+m", b"", frame).replace(b"\x0c", b"")
    return [line[1:-1] for line in plain.splitlines()
            if line.startswith(b"|") and line.endswith(b"|")]


def fixture(levels, views, profile="legacy"):
    game = GlyphCampaign(levels, 60, profile)
    bf = game.bf
    bf.set(game.color, 1)
    for level, x in views:
        game.load_level(level)
        bf.set(game.x, x * 16 + 8)
        bf.set(game.player, 3 * 8 + x)
        bf.literal(b"\x0c")
        game.draw_view()
        game.write_view(reticle=True)
        bf.literal(b"\x1e")
    return bf.source()


class GlyphTests(unittest.TestCase):
    def test_mask_transparency_under_both_reference_vms(self):
        game = GlyphCampaign.__new__(GlyphCampaign)
        bf = game.bf = Emitter()
        game.column_pixels, game.column_inks = bf.cells(3), bf.cells(3)
        slot = bf.cells()
        bf.go(slot)
        bf.emit(",")
        for row in range(3):
            game.paint(row, "W", 2)
        game.brush(slot, ("#####", "#...#", "#####"), "D", 3, 0, 3)
        for row in range(3):
            bf.output(game.column_pixels + row)
        source = bf.source()
        for slot, expected in ((0, b"DDD"), (2, b"DWD"), (4, b"DDD")):
            replay = bytes([slot])
            optimized = play(compile_source(source), replay)
            self.assertEqual(optimized, play(compile_source(source, optimize=False), replay))
            self.assertEqual(optimized[0], expected)

    def test_opaque_wall_and_door_occlude_the_enemy(self):
        levels = (room_at("#...#..#"), room_at("#...D..#"))
        source = fixture(levels, ((1, 3), (2, 3)))
        output, _, _ = play(compile_source(source), b"")
        wall, door = map(viewport, output.split(b"\x1e")[:2])
        self.assertEqual(len(wall), 11)
        self.assertTrue(all(len(row) == 17 for row in door))
        self.assertNotIn(b"S", b"".join(wall + door))
        self.assertNotIn(b"D", b"".join(wall))
        self.assertEqual(door[0], b"D" * 17)
        self.assertTrue(any(b"D " in row or b" D" in row for row in door[2:9]))
        self.assertIn(b"\x1b[93m", output)
        self.assertEqual(set(source) - set(b"><+-.,[]"), set())

    def test_scaled_sentry_and_compiler_with_transparent_holes(self):
        source = fixture((room_at(), room_at(kind="Z")), ((1, 1), (1, 4), (2, 4)))
        output, _, _ = play(compile_source(source), b"")
        far, near, boss = map(viewport, output.split(b"\x1e")[:3])
        self.assertGreater(b"".join(near).count(b"S"), b"".join(far).count(b"S"))
        self.assertGreater(b"".join(boss).count(b"C"), 10)
        self.assertTrue(any(re.search(rb"S[ W.]+S", row) for row in near), near)
        self.assertTrue(any(re.search(rb"C[ W.]+C", row) for row in boss), boss)

    def test_medium_dimensions_and_reticle(self):
        game = GlyphCampaign((room_at(),), 60, "medium")
        legacy = angle_columns(60)
        self.assertEqual((game.ray_offsets()[0], game.ray_offsets()[-1]), (legacy[0], legacy[-1]))
        game.bf.literal(b"\x0c")
        game.draw_view()
        game.write_view(reticle=True)
        source = game.bf.source()
        output, _, _ = play(compile_source(source), b"")
        rows = viewport(output)
        width, height = PROFILES["medium"]
        self.assertEqual([len(row) for row in rows], [width] * height)
        self.assertEqual(rows[height // 2][width // 2:width // 2 + 1], b"+")

    def test_realtime_campaign_routes_are_unchanged(self):
        glyph = compile_source(generate("glyph"))
        baseline = compile_source(generate("realtime"))
        for route, expected in ((VICTORY, b"VICTORY"), (DEFEAT, b"DEFEAT")):
            with self.subTest(expected=expected):
                original, _, _ = play(baseline, route)
                rendered, _, _ = play(glyph, route)
                self.assertTrue(rendered.endswith(expected + b"\n"))
                self.assertEqual(rendered, original)
