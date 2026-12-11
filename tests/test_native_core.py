import struct
import unittest

from bfdoom.combat_routes import MISS_VICTORY
from bfdoom.expansion_routes import DEFEAT
from bfdoom.native import generate_native
from bfdoom.realtime_routes import action, ticks, walk
from bfdoom.vm import compile_source
from tests.test_realtime import play


class NativeCoreTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lab = compile_source(generate_native())
        cls.campaign = compile_source(generate_native("campaign"))

    def test_read_only_render_and_pickup_authority(self):
        header, initial, _ = play(self.lab, b"")
        self.assertEqual(header[:8], b"BFN\x01\x20\x20\x04\x01")
        fields = struct.unpack_from("<26H", header, 8)
        for requests in (bytes([133]) * 10, b""):
            output, state, _ = play(self.lab, requests)
            self.assertEqual(output, header)
            # The last command is explicitly cleared by EOF in both cases.
            self.assertEqual(state, initial)
        replay = action(1) + ticks(1) + walk(1, 48)
        output, state, _ = play(self.lab, replay)
        self.assertEqual(output, header)
        self.assertEqual(state[fields[15]], 5)
        self.assertEqual(state[fields[16]], 18)
        self.assertEqual(int.from_bytes(state[fields[25]:fields[25] + 2], "little"), 49)
        self.assertEqual(state[fields[0] + 6 * (16 * 33 + 7)], 0)

    def test_campaign_uses_brainfuck_endings(self):
        for commands, marker in ((MISS_VICTORY, b"VICTORY\n"), (DEFEAT, b"DEFEAT\n")):
            output, _, _ = play(self.campaign, commands)
            self.assertTrue(output.startswith(b"BFN\x01"))
            self.assertTrue(output.endswith(marker))
