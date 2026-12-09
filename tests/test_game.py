import subprocess
import sys
import unittest
from pathlib import Path

from bfdoom.build import MAP, Game, generate, tile
from bfdoom.vm import COMMANDS, compile_source, run
from tests.test_vm import execute

ROOT = Path(__file__).resolve().parents[1]


class GameTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = (ROOT / "doom.bf").read_bytes()
        cls.program = compile_source(cls.source)

    def frames(self, commands=b""):
        return [frame.splitlines() for frame in execute(self.program, commands).split(b"\x0c")[1:]]

    def test_artifact_is_reproducible_and_pure(self):
        self.assertTrue(self.source)
        self.assertLessEqual(set(self.source), set(COMMANDS))
        self.assertEqual(self.source, generate())

    def test_rendering_and_turns(self):
        frames = self.frames(b"eeeeeqq")
        self.assertEqual([frame[1][-1:] for frame in frames],
                         [b"E", b"S", b"W", b"N", b"E", b"S", b"E", b"N"])
        for frame in frames:
            self.assertEqual(frame[0], b"BFDOOM")
            self.assertEqual(len(frame[2:13]), 11)
            self.assertTrue(all(len(line) == 19 and line.startswith(b"|") and line.endswith(b"|")
                                for line in frame[2:13]))
        self.assertIn(b"E", frames[0][7])
        self.assertNotEqual(frames[0][2:13], frames[1][2:13])

    def test_wall_collision_and_reverse(self):
        initial, blocked = self.frames(b"s")
        self.assertEqual(initial, blocked)
        initial, moved, returned = self.frames(b"ws")
        self.assertNotEqual(initial[2:13], moved[2:13])
        self.assertEqual(initial, returned)

    def test_strafing_and_enemy_collision(self):
        initial, moved, returned = self.frames(b"da")
        self.assertNotEqual(initial[2:13], moved[2:13])
        self.assertEqual(initial, returned)
        before, blocked = self.frames(b"wwwww")[4:]
        self.assertEqual(before[2:13], blocked[2:13])
        self.assertIn(b"HP 2", blocked[1])

    def test_enemy_patrol_uses_turns(self):
        initial, one, two, patrol = self.frames(b"...")
        self.assertEqual(initial, one)
        self.assertEqual(one, two)
        self.assertNotEqual(two[2:13], patrol[2:13])

    def test_shot_hit_miss_and_ammo_floor(self):
        initial, damaged, killed = self.frames(b"ff")
        self.assertIn(b"AMMO 8  LEFT 2", initial[1])
        self.assertIn(b"AMMO 7  LEFT 2", damaged[1])
        self.assertIn(b"AMMO 6  LEFT 1", killed[1])
        missed = self.frames(b"qfffffffff")
        self.assertIn(b"AMMO 0  LEFT 2", missed[-1][1])
        self.assertIn(b"AMMO 0  LEFT 2", missed[-2][1])

    def test_exit_is_locked_until_enemies_are_defeated(self):
        commands = iter(b"ffwwwwwdd")
        output = bytearray()
        tape = run(self.program, lambda: next(commands, None), output.append)
        layout = Game(MAP)
        exit_x, exit_y = next((row.index("X"), y) for y, row in enumerate(MAP) if "X" in row)
        self.assertEqual(tape[layout.player], tile(exit_x, exit_y))
        self.assertEqual(tape[layout.left], 1)
        self.assertGreater(tape[layout.health], 0)
        self.assertNotIn(b"VICTORY", output)
        self.assertNotIn(b"DEFEAT", output)
        self.assertEqual(self.frames(b"ffddffwwwww")[-1][-1], b"VICTORY")

    def test_defeat(self):
        final = self.frames(b"ddwwww" + b"." * 12)[-1]
        self.assertTrue(final[1].startswith(b"HP 0"))
        self.assertEqual(final[-1], b"DEFEAT")

    def test_alternate_map_is_playable(self):
        alternate = compile_source(generate("crossing"))
        self.assertNotEqual(execute(alternate, b"x"), execute(self.program, b"x"))
        self.assertTrue(execute(alternate, b"ffddffwwwwwd").endswith(b"VICTORY\n"))

    def test_ignores_unknown_bytes_and_exits_on_eof_or_x(self):
        self.assertEqual(self.frames(b"?\r\nxww"), self.frames())

    def test_vm_equivalence_through_victory_and_defeat(self):
        plain = compile_source(self.source, optimize=False)
        routes = ((b"ffddffwwwww", b"VICTORY", 12),
                  (b"ddwwww" + b"." * 12, b"DEFEAT", 10))
        for commands, outcome, frames in routes:
            with self.subTest(outcome=outcome):
                expected = execute(self.program, commands)
                self.assertTrue(expected.endswith(outcome + b"\n"))
                self.assertEqual(expected.count(b"\x0c"), frames)
                self.assertEqual(execute(plain, commands), expected)

    def test_cli_runs_artifact_via_byte_streams(self):
        result = subprocess.run([sys.executable, "-m", "bfdoom", "--raw", "doom.bf"],
                                cwd=ROOT, input=b"ffddffwwwww", capture_output=True,
                                check=True, timeout=30)
        self.assertEqual(result.stderr, b"")
        self.assertEqual(result.stdout, execute(self.program, b"ffddffwwwww"))
        self.assertTrue(result.stdout.endswith(b"VICTORY\n"))
