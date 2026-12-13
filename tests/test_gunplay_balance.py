"""Check exact fractional damage by executing the emitted Brainfuck."""

import unittest

from bfdoom.native import GunplayLabCampaign, JUMP_PROFILES, KINETIC_LAB
from bfdoom.vm import compile_source
from tests.test_realtime import play


class GunplayBalanceTests(unittest.TestCase):
    def simulate(self, hits, initial_hp, target=1):
        lab = GunplayLabCampaign((KINETIC_LAB,), jump_profile=JUMP_PROFILES[550])
        bf = lab.bf
        hp = lab.enemies[0][1]
        residue = lab.damage_residue[0]
        bf.set(hp, initial_hp)
        bf.set(lab.target, target)
        with bf.scratch() as remaining:
            bf.set(remaining, hits)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                lab.rifle_hit()
        _, tape, _ = play(compile_source(bf.source()), b"")
        return tape[hp], tape[residue]

    def test_integer_carry_and_exact_ratio(self):
        for hits in (1, 39, 40, 41, 80):
            with self.subTest(hits=hits):
                remaining, residue = self.simulate(hits, 100)
                self.assertEqual((100 - remaining) * 40 + residue, hits * 41)

    def test_miss_and_saturating_lethal_hit(self):
        self.assertEqual(self.simulate(1, 5, target=0), (5, 0))
        self.assertEqual(self.simulate(1, 1), (0, 1))

    def test_rifle_attack_keeps_a_single_query_and_round(self):
        lab = GunplayLabCampaign((KINETIC_LAB,), jump_profile=JUMP_PROFILES[550])
        hp = lab.enemies[0][1]
        lab.bf.set(lab.weapon, 3)
        lab.bf.set(hp, 5)
        lab.attack()
        output, tape, _ = play(compile_source(lab.bf.source()), bytes([1]))
        self.assertEqual(output, b"BFS\x01\x08\x00\x00")
        self.assertEqual(tape[lab.rifle_mag], lab.rifle_capacity - 1)
        self.assertEqual((tape[hp], tape[lab.damage_residue[0]]), (4, 1))

    def test_residues_are_independent_and_reset_on_level_load(self):
        lab = GunplayLabCampaign((KINETIC_LAB,), jump_profile=JUMP_PROFILES[550])
        bf = lab.bf
        hp_a, hp_b = [enemy[1] for enemy in lab.enemies[:2]]
        residue_a, residue_b = lab.damage_residue[:2]
        for hp in (hp_a, hp_b):
            bf.set(hp, 100)
        bf.set(lab.target, 1)
        bf.set(residue_a, 39)
        lab.rifle_hit()
        bf.set(lab.target, 2)
        lab.rifle_hit()
        lab.hit_target(1)
        for cell in (hp_a, residue_a, hp_b, residue_b):
            bf.output(cell)
        lab.load_level(1)
        bf.output(residue_a)
        bf.output(residue_b)
        output, _, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(output, bytes([98, 0, 98, 1, 0, 0]))

    def test_carry_at_lethal_boundary_saturates_and_clears_residue(self):
        self.assertEqual(self.simulate(40, 40), (0, 0))
