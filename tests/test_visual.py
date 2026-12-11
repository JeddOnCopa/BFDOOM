import unittest

from bfdoom.beyond import layout
from bfdoom.combat_routes import MISS_VICTORY
from bfdoom.expansion_routes import DEFEAT
from bfdoom.realtime_routes import action, ticks
from bfdoom.visual import SCENARIOS, VisualCampaign
from bfdoom.vm import compile_source
from tests.test_realtime import play


class VisualTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        lab = layout(16, 16, (2, 4), ((14, 4, "X"), (2, 5, "D"), (2, 6, "K")),
                     (("E", 4, 4),))
        cls.game = VisualCampaign((lab,))
        cls.game.packet_loop()
        cls.program = compile_source(cls.game.bf.source())

    def test_binary_projection_hud_map_and_pitch_limits(self):
        replay = bytes([133, 138, 16, 138, 16, 133, 138, 8, 138, 8, 138, 8, 133])
        out, state, _ = play(self.program, replay)
        size = 20 + 33 * 21 * 2 + 16 * 17 + 1
        self.assertEqual(len(out), 3 * size)
        neutral, up, down = (out[i:i + size] for i in range(0, len(out), size))
        for frame, pitch in ((neutral, 8), (up, 16), (down, 0)):
            self.assertEqual(frame[:8], b"BFG\x01\x21\x15\x10\x10")
            self.assertEqual(frame[14], pitch)
            self.assertEqual(frame[17:19], bytes([6, 12]))
            self.assertIn(b">", frame[-273:-1])
            self.assertEqual(frame[-1], 30)
        self.assertNotEqual(neutral[20:1406], up[20:1406])
        self.assertNotEqual(up[20:1406], down[20:1406])
        self.assertEqual(state[self.game.pitch], 0)

    def test_aim_and_vertical_origin(self):
        g = self.game
        hp = g.enemies[0][1]
        fire = action(1) + ticks(1)
        for name, prefix, expected in (
            ("neutral", b"", 1),
            ("above", bytes([138, 16]), 2),
            ("below", bytes([138, 8]), 2),
            ("crouch", bytes([137, 2]) + ticks(1), 1),
            ("jump", action(64) + ticks(1), 2),
            ("aim down from jump", action(64) + ticks(1) + bytes([138, 2]), 1),
        ):
            with self.subTest(name=name):
                _, tape, _ = play(self.program, prefix + fire)
                self.assertEqual(tape[hp], expected)
                self.assertEqual(tape[g.magazine], 5)

    def test_pause_rejects_pitch(self):
        out, tape, _ = play(self.program, bytes([134, 138, 16, 133]))
        self.assertEqual(out[12], 1)
        self.assertEqual(tape[self.game.pitch], 8)

    def test_interaction_feedback_stays_inside_frame(self):
        out, _, _ = play(self.program, bytes([130, 64, 0]) + action(4) + ticks(1) + bytes([133]))
        self.assertEqual(out[:4], b"BFG\x01")
        self.assertEqual(out[19], 1)

    def test_campaign_transitions_and_endings(self):
        campaign = SCENARIOS["campaign"]
        self.assertEqual(len(campaign), 3)
        self.assertFalse(any(enemy[0] == "Z" for level in campaign[:2] for enemy in level[2]))
        self.assertTrue(any(enemy[0] == "Z" for enemy in campaign[2][2]))
        game = VisualCampaign(campaign)
        game.packet_loop()
        program = compile_source(game.bf.source())
        for sequence, marker in ((MISS_VICTORY, b"VICTORY"), (DEFEAT, b"DEFEAT")):
            with self.subTest(ending=marker):
                output, tape, _ = play(program, sequence)
                self.assertTrue(output.endswith(marker + b"\n"))
                self.assertEqual(tape[game.level], 3)
