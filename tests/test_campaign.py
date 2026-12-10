import unittest
from bfdoom.build import generate

from bfdoom.campaign import Campaign
from bfdoom.build import HEIGHT, SLOPES, tile
from bfdoom.vm import compile_source, run
from tests.raycast_oracle import first_surface, projected_column

INTRO = b"ffddffrwwwww"
MIDDLE = b"awdo2ff1wwaffwaw"
VICTORY = INTRO + MIDDLE + b"aadd2rffrffwwwwaaw"
DEFEAT = INTRO + MIDDLE + b"wwww............."


class CampaignTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.source = generate("cardinal")
        cls.program = compile_source(cls.source)
        cls.game = Campaign()

    def play(self, commands, program=None):
        output = bytearray()
        inputs = iter(commands)
        tape = run(self.program if program is None else program,
                   lambda: next(inputs, None), output.append)
        return bytes(output), tape

    def test_full_campaign_equivalence(self):
        plain = compile_source(self.source, optimize=False)
        for route, ending, frames in ((VICTORY, b"VICTORY", 49), (DEFEAT, b"DEFEAT", 40)):
            with self.subTest(ending=ending):
                output, tape = self.play(route)
                self.assertEqual(tape[self.game.level], 3)
                self.assertTrue(output.endswith(ending + b"\n"))
                self.assertEqual(output.count(b"\x0c"), frames)
                self.assertEqual(self.play(route, plain), (output, tape))

    def test_door_and_inventory(self):
        g = self.game
        output, tape = self.play(INTRO + b"2wwoo")
        self.assertIn(b"Shotgun not acquired.", output)
        self.assertEqual(output.count(b"Door locked."), 2)
        self.assertEqual(tape[g.player], tile(2, 3))
        self.assertEqual(tape[g.turns], len(INTRO) + 2)
        self.assertEqual(tape[g.target], 0)
        self.assertIn(b"D", output.split(b"\x0c")[-1].splitlines()[3])
        _, before_switch = self.play(INTRO + b"awdo")
        output, tape = self.play(INTRO + b"awdo2")
        self.assertNotEqual(tape[g.enemies[0][0]], before_switch[g.enemies[0][0]])
        self.assertEqual(tape[g.weapon], 1)
        self.assertEqual(tape[g.shell_mag], 2)
        self.assertEqual(tape[g.magazine], 6)
        self.assertEqual(tape[g.reserve], 14)
        self.assertEqual(tape[g.turns], len(INTRO) + 5)
        self.assertIn(b"Door opened.", output)
        self.assertIn(b"Enemy attack!", output)

    def test_shotgun_damage_pistol_independence_and_ammo_types(self):
        g = self.game
        _, tape = self.play(INTRO + b"awdo2ff")
        self.assertEqual(tape[g.enemies[0][1]], 0)
        self.assertEqual(tape[g.enemies[1][1]], 2)
        self.assertEqual(tape[g.magazine], 6)
        self.assertEqual(tape[g.shell_mag], 0)
        prefix = INTRO + b"awdo2fs"
        _, tape = self.play(prefix)
        self.assertEqual((tape[g.shell_mag], tape[g.shell_reserve]), (1, 4))
        output, tape = self.play(prefix + b"r2")
        self.assertEqual((tape[g.shell_mag], tape[g.shell_reserve]), (2, 3))
        self.assertEqual(tape[g.magazine], 6)
        self.assertIn(b"Reloaded.", output)
        self.assertEqual(tape[g.turns], len(prefix) + 1)

    def test_transitions_reset_level_objects_and_keep_weapon_state(self):
        g = self.game
        output, tape = self.play(INTRO + MIDDLE)
        self.assertEqual(output.count(b"Entering next level."), 2)
        self.assertEqual((tape[g.level], tape[g.health], tape[g.owned], tape[g.key]), (3, 4, 1, 0))
        self.assertEqual((tape[g.magazine], tape[g.reserve], tape[g.shell_mag]), (4, 14, 0))
        self.assertEqual(tape[g.enemies[0][1]], 12)
        self.assertEqual(tape[g.enemies[1][1]], 0)
        self.assertIn(b"Z - THE COMPILER [############]", output)
        _, equipped = self.play(INTRO + MIDDLE[:-1] + b"2w")
        self.assertEqual((equipped[g.level], equipped[g.weapon], equipped[g.shell_mag]), (3, 1, 0))
        output, tape = self.play(INTRO + MIDDLE + b"aaddaa")
        self.assertEqual((tape[g.health], tape[g.shell_reserve]), (5, 4))
        self.assertEqual(output.count(b"Medkit used."), 1)

    def test_boss_phase_threshold_and_warning(self):
        g = self.game
        route = INTRO + MIDDLE + b"aadd2r"
        _, tape = self.play(route + b"f")
        self.assertEqual((tape[g.enemies[0][1]], tape[g.boss_phase]), (9, 0))
        output, tape = self.play(route + b"ffr")
        self.assertEqual((tape[g.enemies[0][1]], tape[g.boss_phase]), (6, 1))
        self.assertEqual(output.count(b"WARNING:"), 1)
        self.assertIn(b"Z - THE COMPILER [######......]", output)
        output, tape = self.play(route + b"ffrff")
        self.assertEqual(tape[g.enemies[0][1]], 0)
        self.assertEqual(output.count(b"WARNING:"), 1)

    def test_final_exit_does_not_finish_with_boss_alive(self):
        g = self.game
        # Approach the exit along the north corridor while the boss is alive.
        output, tape = self.play(INTRO + MIDDLE + b"wwwaaww")
        self.assertEqual(tape[g.player], tile(6, 1))
        self.assertEqual(tape[g.enemies[0][1]], 12)
        self.assertIn(b"Exit locked: enemies remain.", output)
        self.assertNotIn(b"VICTORY", output)

    def test_color_toggle_is_raw_and_does_not_advance_turn(self):
        output, tape = self.play(b"vv")
        self.assertEqual(output.count(b"\x0c"), 3)
        self.assertEqual(output.count(b"\x1b[36m"), 1)
        self.assertEqual(output.count(b"\x1b[0m"), 1)
        self.assertEqual(tape[self.game.turns], 0)

    def test_bounds_and_full_health_medkit(self):
        rows = ("########", "#......#", "#.HAC..#", "#......#",
                "#......#", "#......#", "#......#", "########")
        game = Campaign(((rows, (1, 2), ()),))
        for cell, value in ((game.reserve, 98), (game.shell_reserve, 97)):
            game.bf.set(cell, value)
        game.turn_loop()
        _, tape = self.play(b"www", compile_source(game.bf.source()))
        self.assertEqual((tape[game.reserve], tape[game.shell_reserve]), (99, 99))
        self.assertEqual(tape[game.health], 5)
        self.assertEqual(tape[game.maze.base + 4 * tile(2, 2)], ord("H"))
        self.assertEqual(tape[game.maze.base + 4 * tile(3, 2)], 0)
        self.assertEqual(tape[game.maze.base + 4 * tile(4, 2)], 0)

    def test_enemy_cadence_and_solid_occupancy(self):
        clean = ("########", "#......#", "#......#", "#......#",
                 "#......#", "#......#", "#......#", "########")
        cases = (
            (clean, (("S", 2, 3),), 1, (tile(4, 3), 0)),
            (clean, (("S", 2, 3), ("T", 4, 3)), 1, (tile(3, 3), tile(4, 3))),
            (clean[:3] + ("#..D...#",) + clean[4:], (("S", 2, 3),), 1, (tile(1, 3), 0)),
            (clean, (("T", 4, 3),), 3, (tile(4, 3), 0)),
            (clean, (("T", 4, 3),), 4, (tile(4, 4), 0)),
        )
        for rows, enemies, turns, expected in cases:
            with self.subTest(enemies=enemies, turns=turns, row=rows[3]):
                game = Campaign(((rows, (1, 1), enemies),))
                for _ in range(turns):
                    game.enemy_turn()
                _, tape = self.play(b"", compile_source(game.bf.source()))
                self.assertEqual(tuple(tape[position] for position, _, _ in game.enemies), expected)

    def test_oracle_for_doors_stalkers_tanks_and_boss(self):
        clean = ("########", "#......#", "#......#", "#......#",
                 "#......#", "#......#", "#......#", "########")
        door = clean[:3] + ("#..D...#",) + clean[4:]
        for terrain, entities in (
            (door, (("S", 4, 3), ("T", 4, 4))),
            (clean, (("S", 4, 3), ("T", 4, 4))),
            (clean, (("Z", 5, 3),)),
        ):
            with self.subTest(entities=entities, door=terrain is door):
                origin = (2, 3)
                game = Campaign(((terrain, origin, entities),))
                game.draw_view()
                for i in range(HEIGHT * len(SLOPES)):
                    game.bf.output(game.screen + i)
                output, tape = self.play(b"", compile_source(game.bf.source()))
                by_tile = {(x, y): char for char, x, y in entities}
                expected = []
                for slope in range(-8, 9):
                    _, time, surface = first_surface(terrain, origin, (1, 0), (0, 1), slope, by_tile)
                    expected.append(projected_column(time, surface))
                self.assertEqual(output.decode("ascii"), "".join("".join(row) for row in zip(*expected)))
                self.assertEqual(tape[game.target], 0 if terrain is door else 1)
