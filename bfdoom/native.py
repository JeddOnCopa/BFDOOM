"""Emit the authoritative gameplay core and its read-only BFN descriptor."""

from .beyond import BeyondCampaign
from .perspective import LAB
from .visual import SCENARIOS, VisualCampaign


class NativeCampaign(VisualCampaign):
    project_aim = False

    def allocate_grid(self):
        self.tick_stamp = self.bf.cells(2)
        return super().allocate_grid()

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            bf.add(self.tick_stamp, 1)
            with bf.zero(self.tick_stamp):
                bf.add(self.tick_stamp + 1, 1)
        super().tick()

    def render_packet(self):
        """Render requests have no effect on the native core."""

    def descriptor(self):
        addresses = (
            self.maze.at(0), self.x_word, self.y_word, self.angle, self.camera_height,
            self.pitch, self.z, self.health, self.weapon, self.key, self.blocking,
            self.paused, self.reloading, self.level, self.left, self.magazine, self.reserve,
            self.shell_mag, self.shell_reserve, self.flash, self.swing, self.hint, self.bob,
            self.switching, self.guard_impact, self.tick_stamp,
        )
        actors = tuple(cell for (tile, hp, _), kind, (phase, timer) in
                       zip(self.enemies, self.kinds, self.actor_fx)
                       for cell in (tile.x, tile.y, hp, kind, phase, timer))
        header = b"BFN\x01" + bytes((self.world_width, self.world_height,
                                    len(self.enemies), len(self.levels)))
        return header + b"".join(cell.to_bytes(2, "little") for cell in (*addresses, *actors))


def generate_native(scenario="lab"):
    game = NativeCampaign((LAB,) if scenario == "lab" else SCENARIOS[scenario])
    game.bf.literal(game.descriptor())
    game.packet_loop()
    return game.bf.source()
