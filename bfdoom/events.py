"""A fixed-capacity event queue emitted into the Brainfuck tape."""


class EventLog:
    def __init__(self, bf, capacity=8):
        self.bf = bf
        self.entries = [tuple(bf.cells() for _ in range(5)) for _ in range(capacity)]

    def append(self, kind, *, subject=None, amount=None, direction=None):
        bf = self.bf
        for older, newer in zip(reversed(self.entries[:-1]), reversed(self.entries[1:])):
            for source, target in zip(older, newer):
                bf.copy(source, target)
        first, who, hp, side, fresh = self.entries[0]
        bf.set(first, kind)
        for source, target in ((subject, who), (amount, hp), (direction, side)):
            if source is None:
                bf.clear(target)
            else:
                bf.copy(source, target)
        bf.set(fresh, 1)

    def present(self, display):
        for kind, subject, amount, direction, fresh in reversed(self.entries):
            with self.bf.consume_if(fresh):
                display(kind, subject, amount, direction)
