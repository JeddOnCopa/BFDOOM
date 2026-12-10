"""An independent game built from the same grid engine."""

from .engine import GridEngine, tile
from .events import EventLog

ROOM = (
    "########",
    "#......#",
    "#......#",
    "#.D.X..#",
    "#......#",
    "#......#",
    "#......#",
    "########",
)


class EngineDemo(GridEngine):
    """A navigation challenge with a blocked direct route and no campaign state."""

    def __init__(self):
        super().__init__(enemy_slots=0)
        self.events = EventLog(self.bf, capacity=2)
        scratch_start = self.allocate_grid()
        self.finish_layout(scratch_start)
        self.load_terrain(ROOM)
        self.bf.set(self.player, tile(1, 3))
        self.bf.set(self.facing, 1)

    def moved(self, terrain):
        with self.bf.equal(terrain, ord("X")):
            self.events.append(1)
            self.bf.clear(self.running)

    def complete(self, kind, subject, amount, direction):
        self.bf.literal(b"DEMO COMPLETE\n")

    def demo_move(self, offset, reverse):
        self.move_player(offset, reverse, self.moved)

    def demo_controls(self):
        """Optional extra input commands."""

    def demo_display(self):
        """Optional presentation before the viewport."""

    def turn_loop(self):
        bf = self.bf
        with bf.loop(self.running):
            self.draw_view()
            bf.literal(b"\x0cBFEngine navigation demo\n")
            self.demo_display()
            self.write_view(reticle=True)
            bf.literal(b"Reach X. WASD move, Q/E turn, X quit\n")
            self.read_key()
            for key in (0, ord("x")):
                with bf.equal(self.command, key):
                    bf.clear(self.running)
            for key, offset, reverse in (
                ("w", self.forward, False), ("s", self.forward, True),
                ("a", self.leftward, False), ("d", self.right, False),
            ):
                with bf.equal(self.command, ord(key)):
                    self.demo_move(offset, reverse)
            for key, direction in (("q", -1), ("e", 1)):
                with bf.equal(self.command, ord(key)):
                    self.rotate(direction)
            self.demo_controls()
        self.events.present(self.complete)


def generate_demo():
    game = EngineDemo()
    game.turn_loop()
    return game.bf.source()
