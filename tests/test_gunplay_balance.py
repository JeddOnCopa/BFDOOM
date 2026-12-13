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
