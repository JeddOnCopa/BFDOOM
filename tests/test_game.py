import subprocess
import sys
import tempfile
from hashlib import sha256
import unittest
from pathlib import Path

from bfdoom.build import MAP, Game, generate, tile
from bfdoom.vm import COMMANDS, compile_source, run
from tests.test_vm import execute

ROOT = Path(__file__).resolve().parents[1]
VICTORY_ROUTE = b"ffddffrwwwww"
DEFEAT_ROUTE = b"fddwwwwr............"


class GameTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = generate("base")
        cls.program = compile_source(cls.source)

    def frames(self, commands=b""):
        return [frame.splitlines() for frame in execute(self.program, commands).split(b"\x0c")[1:]]

    def test_artifact_is_reproducible_and_pure(self):
        self.assertTrue(self.source)
        self.assertLessEqual(set(self.source), set(COMMANDS))
        self.assertEqual(sha256(self.source).hexdigest(),
                         "17579f608e97ee96541698d8399e56cb6e0614fad2fdd82075097b722dd4ce5d")
        self.assertEqual((ROOT / "doom.bf").read_bytes(), generate())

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

    def test_shot_hit_and_magazine_floor(self):
        initial, damaged, killed = self.frames(b"ff")
        self.assertIn(b"MAG 6  RES 12  LEFT 2", initial[1])
        self.assertIn(b"MAG 5  RES 12  LEFT 2", damaged[1])
        self.assertIn(b"MAG 4  RES 12  LEFT 1", killed[1])
        empty = execute(self.program, b"qffffff")
        blocked = execute(self.program, b"qffffffff")
        message = b"Magazine empty. Press R to reload.\n"
        self.assertEqual(blocked, empty + message * 2)
        self.assertIn(b"MAG 0  RES 12  LEFT 2", empty)

    def test_reload_full_magazine_does_not_advance_enemy_turn(self):
        adjacent = execute(self.program, b"ww")
        self.assertIn(b"HP 4  MAG 6  RES 12", adjacent)
        self.assertEqual(execute(self.program, b"wwrr"), adjacent)

    def test_reload_conserves_rounds_and_handles_insufficient_reserve(self):
        frames = self.frames(b"qfffffrffffffrffffr")
        for before, after, loaded, reserve in ((6, 7, 6, 7), (13, 14, 6, 1), (18, 19, 3, 0)):
            with self.subTest(frame=after):
                self.assertIn(f"MAG {loaded}  RES {reserve}".encode("ascii"), frames[after][1])
                self.assertIn(b"Reloaded.", frames[after])
                before_ammo = [int(frames[before][1].split()[i]) for i in (3, 5)]
                self.assertEqual(sum(before_ammo), loaded + reserve)
        self.assertIn(b"MAG 2  RES 1", frames[18][1])
        self.assertIn(b"Reserve empty.", frames[-1])
        for frame in frames:
            magazine, reserve = [int(frame[1].split()[i]) for i in (3, 5)]
            self.assertIn(magazine, range(7))
            self.assertIn(reserve, range(13))

    def test_reserve_exhaustion_rejects_reload_without_advancing_turn(self):
        drained_route = b"qffffffrffffffrffffff"
        drained = execute(self.program, drained_route)
        self.assertIn(b"MAG 0  RES 0", drained.split(b"\x0c")[-1])
        rejected = execute(self.program, drained_route + b"rrf")
        self.assertEqual(rejected, drained + b"Reserve empty.\n" * 2
                         + b"Magazine empty. Press R to reload.\n")

    def test_valid_reload_allows_adjacent_enemy_to_attack(self):
        before, reloaded = self.frames(b"wwfwr")[-2:]
        self.assertIn(b"HP 3  MAG 5  RES 12", before[1])
        self.assertIn(b"HP 2  MAG 6  RES 11", reloaded[1])
        self.assertIn(b"Reloaded.", reloaded)

    def test_pickup_is_visible_and_collectible_once(self):
        approached, collected, returned, revisited = self.frames(b"ewwsw")[2:]
        self.assertTrue(any(b"A" in row for row in approached[2:13]))
        self.assertFalse(any(b"A" in row for row in returned[2:13]))
        for frame in (collected, returned, revisited):
            self.assertIn(b"MAG 6  RES 18", frame[1])
        self.assertIn(b"Ammo collected: +6 reserve.", collected)
        self.assertNotIn(b"Ammo collected: +6 reserve.", revisited)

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
        self.assertEqual(self.frames(VICTORY_ROUTE)[-1][-1], b"VICTORY")

    def test_defeat(self):
        final = self.frames(DEFEAT_ROUTE)[-1]
        self.assertTrue(final[1].startswith(b"HP 0"))
        self.assertEqual(final[-1], b"DEFEAT")

    def test_alternate_map_is_playable(self):
        alternate = compile_source(generate("crossing"))
        self.assertNotEqual(execute(alternate, b"x"), execute(self.program, b"x"))
        self.assertTrue(execute(alternate, VICTORY_ROUTE + b"d").endswith(b"VICTORY\n"))

    def test_ignores_unknown_bytes_and_exits_on_eof_or_x(self):
        self.assertEqual(self.frames(b"?\r\nxww"), self.frames())

    def test_vm_equivalence_through_victory_and_defeat(self):
        plain = compile_source(self.source, optimize=False)
        routes = ((VICTORY_ROUTE, b"VICTORY", 13),
                  (DEFEAT_ROUTE, b"DEFEAT", 11))
        for commands, outcome, frames in routes:
            with self.subTest(outcome=outcome):
                expected = execute(self.program, commands)
                self.assertTrue(expected.endswith(outcome + b"\n"))
                self.assertEqual(expected.count(b"\x0c"), frames)
                self.assertEqual(execute(plain, commands), expected)

    def test_cli_runs_artifact_via_byte_streams(self):
        with tempfile.TemporaryDirectory() as directory:
            classic = Path(directory) / "classic.bf"
            classic.write_bytes(self.source)
            result = subprocess.run([sys.executable, "-m", "bfdoom", "--raw", str(classic)],
                                    cwd=ROOT, input=VICTORY_ROUTE, capture_output=True,
                                    check=True, timeout=30)
        self.assertEqual(result.stderr, b"")
        self.assertEqual(result.stdout, execute(self.program, VICTORY_ROUTE))
        self.assertTrue(result.stdout.endswith(b"VICTORY\n"))
