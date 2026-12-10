"""Assemble the existing campaign rules on the angular grid."""

from .angular import AngularGrid
from .campaign import Campaign
from .levels import LEVELS


class AngularCampaign(AngularGrid, Campaign):
    def __init__(self, levels=LEVELS, fov=60, *, compact_residue=False):
        self.fov = fov
        self.compact_residue = compact_residue
        super().__init__(levels)

    def load_level(self, number):
        super().load_level(number)
        self.spawn_angle(*self.levels[number - 1][1])

    def move(self, offset, reverse=False):
        self.move_angular({self.forward: 0, self.right: 64, self.leftward: -64}[offset],
                          reverse, self.collect)

    def control_note(self):
        self.bf.literal(b"Q/E turn 11.25 deg; [/] fine turn; Z/C forward diagonals.\n")

    def additional_actions(self):
        return {
            "[": lambda: self.fine_rotate(-1), "]": lambda: self.fine_rotate(1),
            "z": lambda: self.move_angular(-32, False, self.collect),
            "c": lambda: self.move_angular(32, False, self.collect),
        }


def generate_angular(levels=LEVELS, fov=60, *, compact_residue=False):
    game = AngularCampaign(levels, fov, compact_residue=compact_residue)
    game.turn_loop()
    return game.bf.source()
