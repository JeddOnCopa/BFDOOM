import unittest

from bfdoom.build import generate
from bfdoom.immersion import FALLEN, HURT, ImmersionCampaign
from bfdoom.levels import LEVELS
from bfdoom.realtime_routes import DEFEAT, MID_SETUP, INTRO, VICTORY, action, ticks
from bfdoom.vm import compile_source
from tests.test_glyph import viewport
from tests.test_realtime import play


FRAME = bytes([133])


class ImmersionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.game = ImmersionCampaign(LEVELS, 60, "legacy")
        source = generate("immersion", profile="legacy")
        assert set(source) <= set(b"><+-.,[]")
        cls.program = compile_source(source)

    def test_shot_pose_and_pause_are_tick_driven(self):
        replay = action(1) + ticks(1)
        frozen = replay + bytes([134]) + ticks(30)
        output, state, _ = play(self.program, FRAME + replay + FRAME + bytes([134]) + ticks(30) + FRAME)
        idle, fired, paused = map(viewport, output.split(b"\x1e")[:3])
        self.assertTrue(any(b"P" in row for row in idle[-4:]))
        self.assertNotEqual(fired, idle)
        self.assertEqual(fired, paused)
        self.assertEqual(state, play(self.program, FRAME + frozen + FRAME)[1])
        self.assertEqual(state[self.game.flash], 7)
        self.assertEqual(state[self.game.magazine], 5)

    def test_opening_and_equipment_follow_actual_gameplay(self):
        unlocked = INTRO + MID_SETUP
        _, tape, _ = play(self.program, unlocked)
        self.assertEqual(tape[self.game.opening], 12)
        output, tape, _ = play(self.program, unlocked + action(16) + ticks(15) + FRAME + ticks(1) + FRAME)
        old, equipped = map(viewport, output.split(b"\x1e")[:2])
        self.assertTrue(any(b"P" in row for row in old[-3:]))
        self.assertTrue(any(b"G" in row for row in equipped[-4:]))
        self.assertEqual(tape[self.game.weapon], 1)
        self.assertEqual(tape[self.game.opening], 0)

    def test_reload_pose_changes_before_existing_reload_completes(self):
        prefix = action(1) + ticks(1)
        replay = prefix + action(2) + ticks(1)
        output, tape, _ = play(self.program, prefix + FRAME + action(2) + ticks(1) + FRAME)
        firing, lowered = map(viewport, output.split(b"\x1e")[:2])
        self.assertNotEqual(firing, lowered)
        self.assertEqual(tape[self.game.magazine], 5)
        _, complete, _ = play(self.program, replay + ticks(45))
        self.assertEqual((complete[self.game.magazine], complete[self.game.reserve]), (6, 11))

    def test_enemy_hit_and_death_are_distinct(self):
        phase, clock = self.game.actor_fx[0]
        first = action(1) + ticks(1)
        _, hurt, _ = play(self.program, first)
        self.assertEqual((hurt[phase], hurt[clock], hurt[self.game.enemies[0][1]]), (HURT, 10, 1))
        _, fallen, _ = play(self.program, first + ticks(11) + action(1) + ticks(1))
        self.assertEqual((fallen[phase], fallen[clock], fallen[self.game.enemies[0][1]]), (FALLEN, 24, 0))

    def test_full_campaign_balance_matches_glyph(self):
        glyph = compile_source(generate("glyph"))
        for route in (VICTORY, DEFEAT):
            self.assertEqual(play(self.program, route)[0], play(glyph, route)[0])
