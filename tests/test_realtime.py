import unittest
from pathlib import Path

from bfdoom.build import generate
from bfdoom.levels import LEVELS
from bfdoom.realtime import RealTimeCampaign
from bfdoom.realtime_routes import DEFEAT, VICTORY
from bfdoom.vm import compile_source, run

FRAME = bytes([133])
FIRE = bytes([132, 1])
RELOAD = bytes([132, 2])
PAUSE = bytes([134])


def ticks(count):
    return bytes([128, count])


def held(mask):
    return bytes([129, mask])


def play(program, replay):
    output = bytearray()
    pointer = []
    commands = iter(replay)
    tape = run(program, lambda: next(commands, None), output.append,
               on_finish=lambda final_pointer, steps: pointer.append(final_pointer))
    return bytes(output), bytes(tape), pointer[0]


class RealTimeTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.game = RealTimeCampaign(LEVELS, 60)
        cls.source = generate("realtime")
        cls.program = compile_source(cls.source)

    def state(self, replay):
        return play(self.program, replay)[1]

    def test_reproducible_artifact(self):
        checked_in = Path(__file__).resolve().parents[1] / "realtime.bf"
        self.assertEqual(self.source, checked_in.read_bytes())
        self.assertLessEqual(set(self.source), set(b"><+-.,[]"))

    def test_held_release_opposites_and_diagonal(self):
        g = self.game
        initial = self.state(b"")
        direct = self.state(held(1) + ticks(16) + held(0) + ticks(12))
        self.assertEqual((direct[g.x] - initial[g.x], direct[g.y] - initial[g.y]), (16, 0))
        cancelling = self.state(held(3) + ticks(16))
        self.assertEqual(cancelling[g.x], initial[g.x])
        diagonal = self.state(held(9) + ticks(8))
        self.assertEqual((diagonal[g.x] - initial[g.x], diagonal[g.y] - initial[g.y]), (5, 5))
        sliding = self.state(held(9) + ticks(16))
        self.assertEqual((sliding[g.x] - initial[g.x], sliding[g.y] - initial[g.y]), (11, 5))

    def test_wall_with_large_tick_packet(self):
        g = self.game
        tape = self.state(held(2) + ticks(255))
        self.assertEqual(tape[g.x], 18)

    def test_pause_turn_mouse_and_wrap(self):
        g = self.game
        replay = held(16) + ticks(4) + PAUSE + ticks(255)
        self.assertEqual(self.state(replay)[g.angle], 252)
        replay += PAUSE + bytes([130, 5, 0, 136, 1, 130, 255, 255])
        self.assertEqual(self.state(replay)[g.angle], 255)

    def test_fire_cadence_reload_and_pause(self):
        g = self.game
        replay = bytes([131, 1]) + ticks(12)
        self.assertEqual(self.state(replay)[g.magazine], 5)
        replay += ticks(1) + bytes([131, 0])
        tape = self.state(replay)
        self.assertEqual((tape[g.magazine], tape[g.shots]), (4, 2))
        replay += RELOAD + ticks(45) + PAUSE + ticks(255) + PAUSE
        tape = self.state(replay)
        self.assertEqual((tape[g.magazine], tape[g.reserve], tape[g.reloading]), (4, 12, 1))
        tape = self.state(replay + ticks(1))
        self.assertEqual((tape[g.magazine], tape[g.reserve], tape[g.reloading]), (6, 10, 0))

    def test_enemies_advance_without_input(self):
        g = self.game
        self.assertEqual(self.state(ticks(29))[g.turns], 0)
        self.assertEqual(self.state(ticks(30))[g.turns], 1)
        self.assertEqual(self.state(ticks(255))[g.turns], 8)

    def test_presentation_rate_does_not_change_gameplay(self):
        g = self.game
        sparse = held(9) + ticks(8) + FIRE + ticks(8) + FRAME
        frequent = held(9) + (ticks(2) + FRAME) * 4 + FIRE + (ticks(2) + FRAME) * 4
        output, first, _ = play(self.program, sparse)
        other, second, _ = play(self.program, frequent)
        self.assertEqual(output.count(b"\x1e"), 1)
        self.assertEqual(other.count(b"\x1e"), 8)
        for address in (g.x, g.y, g.angle, g.health, g.shots, g.magazine, g.enemy_clock):
            self.assertEqual(first[address], second[address])

    def test_python_reference_equivalence(self):
        replay = held(9) + ticks(3) + FIRE + ticks(1) + FRAME + PAUSE + ticks(20)
        raw = compile_source(self.source, optimize=False)
        self.assertEqual(play(raw, replay), play(self.program, replay))

    def test_complete_campaign_endings(self):
        g = self.game
        for replay, ending in ((VICTORY, b"VICTORY\n"), (DEFEAT, b"DEFEAT\n")):
            with self.subTest(ending=ending):
                output, tape, _ = play(self.program, replay)
                self.assertEqual(tape[g.level], 3)
                self.assertTrue(output.endswith(ending), output)
