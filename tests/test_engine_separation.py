import unittest
from pathlib import Path
from tempfile import TemporaryDirectory
import json

from bfdoom.build import generate
from bfdoom.campaign import Campaign
from bfdoom.config import read_config
from bfdoom.emitter import Emitter
from bfdoom.engine import GridEngine, tile
from bfdoom.events import EventLog
from bfdoom.vm import compile_source, run

OPEN = ("########", "#......#", "#......#", "#......#",
        "#......#", "#......#", "#......#", "########")


def play(source, keys=b""):
    output = bytearray()
    stream = iter(keys)
    tape = run(compile_source(source), lambda: next(stream, None), output.append)
    return bytes(output), tape


class EngineSeparationTests(unittest.TestCase):
    def test_independent_demo_reuses_collision_and_reaches_exit(self):
        program = generate("engine-demo")
        self.assertLessEqual(set(program), set(b"><+-.,[]"))
        blocked, _ = play(program, b"wwx")
        self.assertNotIn(b"DEMO COMPLETE", blocked)
        done, _ = play(program, b"wwawwwd")
        self.assertTrue(done.endswith(b"DEMO COMPLETE\n"))
        self.assertNotIn(b"PISTOL", done)

    def test_relative_damage_directions_and_diagonals(self):
        engine = GridEngine(enemy_slots=0)
        bf = engine.bf
        attacker, result = bf.cells(), bf.cells()
        bf.set(engine.player, tile(3, 3))
        bf.go(attacker)
        bf.emit(",")
        with bf.loop(attacker):
            bf.go(engine.facing)
            bf.emit(",")
            engine.relative_direction(attacker, result)
            bf.output(result)
            bf.go(attacker)
            bf.emit(",")
        positions = ((3, 2), (4, 3), (3, 4), (2, 3), (4, 2), (2, 4), (4, 1), (3, 3))
        expected = (
            (1, 2, 3, 4, 1, 3, 1, 0),
            (4, 1, 2, 3, 1, 3, 4, 0),
            (3, 4, 1, 2, 3, 1, 3, 0),
            (2, 3, 4, 1, 3, 1, 2, 0),
        )
        inputs = bytes(value for facing in range(4) for position in positions
                       for value in (tile(*position), facing))
        output, _ = play(bf.source(), inputs)
        self.assertEqual(output, bytes(value for row in expected for value in row))

    def test_multiple_attacks_are_ordered_and_not_replayed(self):
        game = Campaign(((OPEN, (3, 3), (("T", 3, 2), ("E", 4, 3))),))
        game.turn_loop()
        output, tape = play(game.bf.source(), b"v.v")
        frames = output.split(b"\x0c")[1:]
        self.assertEqual(tape[game.health], 2)
        self.assertEqual(tape[game.turns], 1)
        damage = frames[2]
        self.assertIn(b"\x1b[31mEnemy attack!", damage)
        first = damage.index(b"DAMAGE FROM LEFT\nTANK HIT: -2 HP")
        second = damage.index(b"DAMAGE FROM FRONT\nSENTRY HIT: -1 HP")
        self.assertLess(first, second)
        self.assertIn(b"CRITICAL HEALTH", damage)
        self.assertNotIn(b"DAMAGE FROM", frames[3])
        self.assertIn(b"Recent: damage damage", frames[3])

    def test_event_fifo_evicts_oldest_and_clears_fresh_only(self):
        bf = Emitter()
        log = EventLog(bf, capacity=3)
        for kind in (1, 2, 3, 4):
            log.append(kind)
        log.present(lambda kind, *payload: bf.output(kind))
        log.present(lambda kind, *payload: bf.output(kind))
        output, tape = play(bf.source())
        self.assertEqual(output, bytes((2, 3, 4)))
        self.assertEqual([tape[entry[0]] for entry in log.entries], [4, 3, 2])

    def test_minimap_hides_then_retains_last_seen_positions(self):
        room = ("########", "#...#..#", "#...#..#", "#...DA.#",
                "#...#..#", "#...#..#", "#...#..#", "########")
        game = Campaign(((room, (2, 3), (("E", 6, 3),)),))
        bf = game.bf
        game.render()
        with bf.scratch() as door:
            bf.set(door, tile(4, 3))
            game.maze.clear_at(door)
            game.visible_terrain.clear_at(door)
        game.render()
        bf.set(game.facing, 0)
        bf.set(game.enemies[0][0], tile(6, 4))
        game.render()
        output, _ = play(bf.source())
        frames = [frame.splitlines() for frame in output.split(b"\x0c")[1:]]
        grid = [frame[14:22] for frame in frames]
        self.assertEqual(grid[0][3], b"#.>.D..#")
        self.assertEqual(grid[1][3], b"#.>..AE#")
        self.assertEqual(grid[2][3], b"#.^..Ae#")
        self.assertEqual(grid[2][4], b"#...#..#")
        self.assertEqual(frames[1][8][9:10], b"+")
        self.assertNotIn(b"Aim target: E", frames[0])
        self.assertIn(b"Aim target: E", frames[1])
        self.assertNotIn(b"Aim target: E", frames[2])

    def test_json_is_validated_and_assembled_reproducibly(self):
        rows = list(OPEN)
        rows[3] = "#...X..#"
        level = {"rows": rows, "spawn": [2, 3], "enemies": []}
        with TemporaryDirectory() as temporary:
            path = Path(temporary) / "level.json"
            path.write_text(json.dumps({"levels": [level]}), encoding="utf-8")
            data = read_config(path)
            artifact = generate("cardinal", levels=data)
            self.assertEqual(artifact, generate("cardinal", levels=data))
            output, _ = play(artifact, b"ww")
            self.assertTrue(output.endswith(b"VICTORY\n"))
            level["rows"][0] = "........"
            path.write_text(json.dumps({"levels": [level]}), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "perimeter"):
                read_config(path)
