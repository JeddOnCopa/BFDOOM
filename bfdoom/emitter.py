"""Addressed Brainfuck emitter with lexical scratch cells."""

from contextlib import contextmanager


class Emitter:
    def __init__(self):
        self.code = []
        self.pointer = 0
        self.next_cell = 0
        self.scratch_limit = None

    def cells(self, count=1):
        start = self.next_cell
        self.next_cell += count
        return start

    def emit(self, instructions):
        self.code.append(instructions)

    def go(self, cell):
        delta = cell - self.pointer
        self.emit(">" * delta if delta >= 0 else "<" * -delta)
        self.pointer = cell

    def add(self, cell, delta):
        self.go(cell)
        delta = (delta + 128) % 256 - 128
        self.emit("+" * delta if delta >= 0 else "-" * -delta)

    def clear(self, cell):
        self.go(cell)
        self.emit("[-]")

    def set(self, cell, value):
        self.clear(cell)
        self.add(cell, value)

    @contextmanager
    def scratch(self, count=1):
        start = self.cells(count)
        if self.scratch_limit is not None and self.next_cell > self.scratch_limit:
            raise ValueError("engine scratch region exhausted")
        try:
            yield start
        finally:
            for cell in range(start, start + count):
                self.clear(cell)
            self.next_cell = start

    @contextmanager
    def loop(self, cell):
        self.go(cell)
        self.emit("[")
        yield
        self.go(cell)
        self.emit("]")

    def transfer(self, source, destination):
        with self.loop(source):
            self.add(source, -1)
            self.add(destination, 1)

    def add_from(self, source, destination):
        with self.scratch() as saved:
            with self.loop(source):
                self.add(source, -1)
                self.add(destination, 1)
                self.add(saved, 1)
            self.transfer(saved, source)

    def copy(self, source, destination):
        self.clear(destination)
        self.add_from(source, destination)

    @contextmanager
    def consume_if(self, flag):
        with self.loop(flag):
            self.clear(flag)
            yield

    @contextmanager
    def zero(self, cell):
        with self.scratch(2) as test:
            flag = test + 1
            self.copy(cell, test)
            self.set(flag, 1)
            with self.consume_if(test):
                self.clear(flag)
            with self.consume_if(flag):
                yield

    @contextmanager
    def equal(self, cell, value):
        with self.scratch() as difference:
            self.copy(cell, difference)
            self.add(difference, -value)
            with self.zero(difference):
                yield

    @contextmanager
    def same(self, left, right):
        with self.scratch() as difference:
            self.copy(left, difference)
            with self.scratch() as saved:
                self.copy(right, saved)
                with self.loop(saved):
                    self.add(saved, -1)
                    self.add(difference, -1)
            with self.zero(difference):
                yield

    @contextmanager
    def nonzero(self, cell):
        with self.scratch() as test:
            self.copy(cell, test)
            with self.consume_if(test):
                yield

    def output(self, cell):
        self.go(cell)
        self.emit(".")

    def literal(self, data):
        with self.scratch() as cell:
            previous = 0
            for byte in data:
                self.add(cell, byte - previous)
                self.output(cell)
                previous = byte

    def source(self):
        return "".join(self.code).encode("ascii")


class IndexedBytes:
    """Four cells per entry: value, remaining index, trail, result."""

    def __init__(self, bf, values):
        self.bf = bf
        self.base = bf.cells(4 * (len(values) + 1)) + 4
        for index, value in enumerate(values):
            if value:
                bf.set(self.base + 4 * index, value)

    def load(self, values):
        for index, value in enumerate(values):
            self.bf.set(self.base + 4 * index, value)

    def set_at(self, index, value):
        bf = self.bf
        bf.copy(index, self.base + 1)
        bf.go(self.base + 1)
        bf.emit("[->+<[->>>>+<<<<]>>>>]")
        bf.emit("<[-]" + "+" * value + "<<[-<<<<]>>")
        bf.pointer = self.base

    def clear_at(self, index):
        self.set_at(index, 0)

    def write(self, index, value):
        bf = self.bf
        bf.copy(index, self.base + 1)
        bf.copy(value, self.base + 3)
        bf.go(self.base + 1)
        # Carry both index and payload right. Restore the trail after the write.
        bf.emit("[->+<[->>>>+<<<<]>>[->>>>+<<<<]>>]<[-]>>>[-<<<+>>>]<<<<<[-<<<<]>>")
        bf.pointer = self.base

    def read(self, index, result):
        bf = self.bf
        bf.copy(index, self.base + 1)
        bf.go(self.base + 1)
        # Walk right with the remaining index, leaving a trail of ones.
        bf.emit("[->+<[->>>>+<<<<]>>>>]")
        # Copy the selected byte into the result lane and restore the value.
        bf.emit("<[->+>>+<<<]>[-<+>]")
        # Walk the trail back to the sentinel, carrying the result.
        bf.emit("<<<[->>>>>[-<<<<+>>>>]<<<<<<<<<]>>>>>")
        bf.pointer = self.base + 3
        bf.clear(result)
        bf.transfer(self.base + 3, result)
