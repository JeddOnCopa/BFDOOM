import unittest

from bfdoom.build import generate
from bfdoom.combat import COMBAT_LEVELS, CombatCampaign
from bfdoom.combat_routes import CROUCH, GUARD, JUMP, MELEE, MISS_VICTORY, RELEASE
from bfdoom.expansion_routes import DEFEAT
from bfdoom.realtime_routes import action, held, ticks, walk
from bfdoom.vm import compile_source
from tests.test_realtime import play


def lab(enemy=(5, 7), *, door=False):
    rows = [list("#" * 16 if y in (0, 15) else "#" + "." * 14 + "#") for y in range(16)]
    rows[1][1] = "X"
    if door:
        rows[7][4] = "D"
    level = (tuple("".join(row) for row in rows), (3, 7), (("E", *enemy),))
    return CombatCampaign((level,), 60, "legacy")


class CombatTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.game = CombatCampaign(COMBAT_LEVELS, 60, "legacy")
        source = generate("combat-momentum")
        assert set(source) <= set(b"><+-.,[]")
        cls.program = compile_source(source)

    def test_melee_ray_range_diagonal_and_closed_door(self):
        for enemy, angle, x, door, hp in (
            ((5, 7), 0, 48, False, 0),  # Exactly two tiles to the entry face.
            ((6, 7), 0, 63, False, 2),  # Two tiles plus one subcell.
            ((5, 7), 0, 56, True, 2),
            ((4, 8), 32, 56, False, 0),
            ((5, 9), 32, 56, False, 2),
            ((5, 7), 128, 56, False, 2),
        ):
            with self.subTest(enemy=enemy, angle=angle, x=x, door=door):
                g = lab(enemy, door=door)
                g.bf.set(g.weapon, 2)
                g.bf.set(g.angle, angle)
                g.bf.set(g.x, x)
                g.attack()
                _, tape, _ = play(compile_source(g.bf.source()), b"")
                self.assertEqual((tape[g.enemies[0][1]], tape[g.magazine], tape[g.reserve],
                                  tape[g.cooldown]), (hp, 6, 12, 18))

    def test_guard_only_blocks_frontal_contact(self):
        for enemy, early, health in (((4, 7), True, 5), ((3, 8), True, 3),
                                     ((2, 7), True, 3), ((4, 7), False, 3),
                                     ((5, 7), False, 5)):
            with self.subTest(enemy=enemy, early=early):
                g = lab(enemy)
                bf = g.bf
                if early:
                    bf.set(g.blocking, 1)
                with bf.scratch(2) as requested:
                    bf.set(requested, 2)
                    g.deal_adjacent_damage(g.enemies[0][0], requested, g.health, requested + 1)
                if not early:
                    bf.set(g.blocking, 1)
                _, tape, _ = play(compile_source(bf.source()), b"")
                self.assertEqual(tape[g.health], health)
                self.assertEqual(tape[g.guard_impact], 8 if early and health == 5 else 0)

    def test_weapon_select_guard_release_and_recovery(self):
        g = self.game
        replay = MELEE + GUARD + action(1) + ticks(1)
        _, blocked, _ = play(self.program, replay)
        self.assertEqual((blocked[g.weapon], blocked[g.swing], blocked[g.magazine]), (2, 0, 6))
        replay += RELEASE + action(1) + ticks(1) + action(1) + ticks(1)
        _, attack, _ = play(self.program, replay)
        self.assertEqual((attack[g.swing], attack[g.cooldown], attack[g.magazine]), (11, 17, 6))

    def test_guard_does_not_mask_second_attacker(self):
        g = lab((4, 7))
        bf = g.bf
        bf.set(g.blocking, 1)
        side = g.enemies[1][0]
        bf.set(side, g.tile_index(3, 8))
        with bf.scratch(2) as requested:
            bf.set(requested, 2)
            for attacker in (g.enemies[0][0], side):
                g.deal_adjacent_damage(attacker, requested, g.health, requested + 1)
        _, tape, _ = play(compile_source(bf.source()), b"")
        self.assertEqual((tape[g.health], tape[g.guard_impact]), (3, 8))

    def test_gravity_jump_lockout_and_height(self):
        g = self.game
        replay = held(1) + JUMP + ticks(1)
        _, initial, _ = play(self.program, replay)
        self.assertEqual((initial[g.z], initial[g.velocity], initial[g.camera_height]), (7, 6, 19))
        _, airborne, _ = play(self.program, replay + JUMP + ticks(1))
        self.assertEqual(airborne[g.z], 13)
        self.assertGreater(airborne[g.x], 24)
        _, landed, _ = play(self.program, replay + ticks(14))
        self.assertEqual((landed[g.z], landed[g.velocity], landed[g.air]), (0, 0, 0))
        _, crouched, _ = play(self.program, replay + ticks(14) + CROUCH + action(1) + ticks(1))
        self.assertEqual((crouched[g.body_height], crouched[g.camera_height], crouched[g.magazine]),
                         (9, 7, 5))
        _, standing, _ = play(self.program, replay + ticks(14) + CROUCH + ticks(1) + RELEASE + ticks(1))
        self.assertEqual((standing[g.body_height], standing[g.camera_height]), (16, 12))

    def test_ammunition_caches_and_no_duplicate_pickup(self):
        g = self.game
        for rows, _, _ in COMBAT_LEVELS:
            terrain = "".join(rows)
            self.assertGreaterEqual(terrain.count("A") + terrain.count("C"), 2)
            self.assertGreater(terrain.count("C"), 0)
        path = walk(1, 32)
        out, cache, _ = play(self.program, path + bytes([133]))
        self.assertEqual(cache[g.reserve], 24)
        self.assertIn(b"RES 24", out)
        _, revisit, _ = play(self.program, path + walk(2, 32) + path)
        self.assertEqual(revisit[g.reserve], 24)
        near_cap = lab()
        bf = near_cap.bf
        bf.set(near_cap.reserve, 97)
        with bf.scratch() as terrain:
            bf.set(terrain, ord("A"))
            near_cap.collect(terrain)
        _, capped, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(capped[near_cap.reserve], 99)

    def test_campaign_victory_with_misses_and_defeat(self):
        for sequence, marker in ((MISS_VICTORY, b"VICTORY"), (DEFEAT, b"DEFEAT")):
            with self.subTest(marker=marker):
                out, tape, _ = play(self.program, sequence)
                self.assertTrue(out.endswith(marker + b"\n"), out)
                self.assertEqual(tape[self.game.level], 3)
                if marker == b"VICTORY":
                    self.assertEqual(tape[self.game.kills], 12)
