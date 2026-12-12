"""Exercise the Kinetic profile through the Brainfuck byte protocol."""

import struct
import unittest

from bfdoom.combat_routes import CROUCH, RELEASE
from bfdoom.native import generate_native
from bfdoom.realtime_routes import action, ticks, walk
from bfdoom.vm import compile_source
from tests.test_realtime import play


class KineticCoreTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.program = compile_source(generate_native("game-feel", kinetic=True))
        header, _, _ = play(cls.program, b"")
        cls.fields = struct.unpack_from("<26H", header, 8)

    def state(self, packets):
        return play(self.program, packets)[1]

    def coordinates(self, packets):
        state = self.state(packets)
        return tuple(int.from_bytes(state[at:at + 2], "little")
                     for at in self.fields[1:3])

    def test_crouch_halves_forward_and_reverse_speed(self):
        x, y = self.coordinates(b"")
        for direction, sign in ((1, 1), (2, -1)):
            with self.subTest(direction=direction):
                self.assertEqual(self.coordinates(walk(direction, 12)), (x + sign * 12, y))
                self.assertEqual(self.coordinates(CROUCH + walk(direction, 12)), (x + sign * 6, y))

    def test_stance_changes_preserve_fractional_movement(self):
        x, y = self.coordinates(b"")
        sequence = CROUCH + walk(1, 1) + RELEASE + walk(1, 1) + CROUCH + walk(1, 1)
        self.assertEqual(self.coordinates(sequence), (x + 2, y))

    def test_preserves_jump_trajectory(self):
        jump = action(64)
        self.assertEqual(
            [self.state(jump + ticks(1) + jump + ticks(n - 1))[self.fields[6]]
             for n in range(1, 10)],
            [4, 7, 9, 10, 10, 9, 7, 4, 0],
        )
