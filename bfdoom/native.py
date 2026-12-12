"""Emit the authoritative gameplay core and its read-only BFN descriptor."""

from .beyond import layout
from .perspective import LAB
from .visual import SCENARIOS, VisualCampaign


GAME_FEEL_LAB = layout(
    16, 16, (2, 7), ((4, 7, "A"), (5, 7, "K"), (7, 7, "D"), (13, 7, "X"),
                     (3, 9, "H"), (12, 10, "C")),
    (("E", 10, 7),),
    ((7, 1, 7, 6), (7, 8, 7, 10), (3, 4, 5, 4), (9, 5, 10, 5), (7, 12, 7, 14)),
)


class NativeCampaign(VisualCampaign):
    project_aim = False
    jump_impulse = 4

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


class KineticCampaign(NativeCampaign):
    def motion_delta(self, vector, remainder, divisor=8):
        bf = self.bf
        # Scale the signed heading component before adding the existing
        # remainder so stance changes preserve the same fixed-point units.
        with bf.nonzero(self.crouching):
            with bf.scratch(4) as magnitude:
                negative, half, discarded = range(magnitude + 1, magnitude + 4)
                self.math.signed_byte(vector, magnitude, negative)
                self.math.split(magnitude, 2, half, discarded)
                bf.clear(vector)
                with bf.zero(negative):
                    bf.copy(half, vector)
                with bf.nonzero(negative):
                    with bf.loop(half):
                        bf.add(half, -1)
                        bf.add(vector, -1)
        super().motion_delta(vector, remainder, divisor)


class SpatialKineticCampaign(KineticCampaign):
    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            with bf.scratch() as acknowledgement:
                bf.literal(b"BFS\x01\x04")
                bf.go(acknowledgement)
                bf.emit(",")
        super().tick()

    def aim(self):
        # The host services this request at the exact VM input boundary.
        # Brainfuck still consumes ammunition and applies the returned hit.
        bf = self.bf
        bf.clear(self.target)
        for weapon, magazine in ((0, self.magazine), (1, self.shell_mag)):
            with bf.equal(self.weapon, weapon):
                with bf.nonzero(magazine):
                    bf.literal(b"BFS\x01\x03")
                    bf.go(self.target)
                    bf.emit(",")


def generate_native(scenario="lab", *, kinetic=False, spatial_preview=False):
    levels = (LAB,) if scenario == "lab" else (GAME_FEEL_LAB,) if scenario == "game-feel" else SCENARIOS[scenario]
    core = NativeCampaign
    if kinetic:
        core = SpatialKineticCampaign if spatial_preview else KineticCampaign
    game = core(levels)
    game.bf.literal(game.descriptor())
    game.packet_loop()
    return game.bf.source()
