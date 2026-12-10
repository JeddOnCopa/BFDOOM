"""A standalone scene for checking angular rays and sliding without combat."""

from .angular import AngularGrid
from .demo import EngineDemo


class AngularDemo(AngularGrid, EngineDemo):
    def __init__(self, fov=60):
        self.fov = fov
        super().__init__()
        self.spawn_angle(1, 3)

    def demo_display(self):
        self.heading(b"NESW")
        self.bf.literal(b"  X/16 ")
        self.show_coordinate(self.x)
        self.bf.literal(b"  Y/16 ")
        self.show_coordinate(self.y)
        self.bf.literal(b"\nQ/E: 8 angle units. [/] fine turn.\n")

    def show_coordinate(self, axis):
        bf = self.bf
        with bf.scratch(2) as whole:
            fraction = whole + 1
            self.math.split(axis, 16, whole, fraction)
            self.number(whole)
            bf.literal(b"+")
            self.number(fraction)
            bf.literal(b"/16")

    def demo_move(self, offset, reverse):
        self.move_angular({self.forward: 0, self.right: 64, self.leftward: -64}[offset],
                          reverse, self.moved)

    def demo_controls(self):
        for key, delta in (("[", -1), ("]", 1)):
            with self.bf.equal(self.command, ord(key)):
                self.fine_rotate(delta)


def generate_angular_demo(fov=60):
    game = AngularDemo(fov)
    game.turn_loop()
    return game.bf.source()
