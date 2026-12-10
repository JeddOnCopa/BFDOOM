import re
import unittest

from bfdoom.build import generate
from bfdoom.expansion import EXPERIMENTS, ExpansionCampaign, LEVELS
from bfdoom.expansion_routes import COURT, DEFEAT, FIRST, VICTORY
from bfdoom.realtime_routes import held, ticks
from bfdoom.vm import compile_source
from tests.test_glyph import viewport
from tests.test_realtime import play


class ExpansionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.game = ExpansionCampaign(LEVELS, 60, "medium")
        cls.source = generate("expansion", profile="medium")
        cls.program = compile_source(cls.source)

    def test_byte_grid_capacity(self):
        self.assertEqual(EXPERIMENTS["A"], (16, 4))
        for width, _ in list(EXPERIMENTS.values())[1:]:
            self.assertGreater(width * width - 1, 255)
            self.assertGreater((width - 2) * 16 + 8, 255)
        self.assertLessEqual(set(self.source), set(b"><+-.,[]"))

    def test_campaign_routes_and_all_four_slots(self):
        g = self.game
        for replay, level in ((FIRST, 2), (COURT, 3)):
            with self.subTest(level=level):
                _, tape, _ = play(self.program, replay)
                self.assertEqual(tape[g.level], level)
                self.assertEqual(tape[g.left], 4)
                self.assertEqual(tape[g.kills], (level - 1) * 4)
        for replay, ending in ((VICTORY, b"VICTORY"), (DEFEAT, b"DEFEAT")):
            with self.subTest(ending=ending):
                result, tape, _ = play(self.program, replay)
                self.assertTrue(result.endswith(ending + b"\n"), result)
                self.assertEqual(tape[g.level], 3)
                if ending == b"VICTORY":
                    self.assertEqual(tape[g.kills], 12)
                    self.assertEqual(tape[g.enemies[3][1]], 0)

    def test_frame_preserves_high_index_player_and_enemy_markers(self):
        rows = ("#" * 16,) + ("#" + "." * 14 + "#",) * 14 + ("#" * 16,)
        rows = rows[:14] + (rows[14][:1] + "X" + rows[14][2:], rows[15])
        source = generate("expansion", levels=((rows, (13, 12), (
            ("E", 14, 12), ("S", 14, 11), ("T", 14, 13), ("Z", 10, 13),
        )),))
        output, tape, _ = play(compile_source(source), bytes([133, 0]))
        self.assertEqual(len(viewport(output)), 11)
        minimap = [row for row in output.splitlines() if re.fullmatch(rb"[#.DX<>^vESKZTea-z]+", row)]
        self.assertEqual(len(minimap), 16)
        self.assertTrue(all(len(row) == 16 for row in minimap))
        self.assertEqual(minimap[12][13:15], b">E")
        self.assertEqual(tape[self.game.player], 205)

    def test_far_perimeter_stops_subcell_movement(self):
        rows = ("#" * 16,) + ("#" + "." * 14 + "#",) * 14 + ("#" * 16,)
        rows = rows[:1] + ("#X" + rows[1][2:],) + rows[2:]
        g = ExpansionCampaign(((rows, (14, 14), ()),), 60, "legacy")
        g.packet_loop()
        _, tape, _ = play(compile_source(g.bf.source()), held(1) + ticks(24))
        self.assertEqual((tape[g.x], tape[g.player]), (237, 238))
