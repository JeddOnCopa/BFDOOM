"""Build-time emitters for segmented grids. Operands live on the BF tape."""

from contextlib import contextmanager
from dataclasses import dataclass
from .emitter import Emitter, IndexedBytes


@dataclass(frozen=True)
class Tile:
    x: int
    y: int


class SpatialEmitter(Emitter):
    def __init__(self, width):
        super().__init__()
        self.width = width

    def set(self, cell, value):
        if isinstance(cell, Tile):
            self.set(cell.x, value % self.width)
            self.set(cell.y, value // self.width)
        else:
            super().set(cell, value)

    def clear(self, cell):
        if isinstance(cell, Tile):
            self.clear(cell.x)
            self.clear(cell.y)
        else:
            super().clear(cell)

    def copy(self, source, destination):
        if isinstance(source, Tile):
            if source != destination:
                self.copy(source.x, destination.x)
                self.copy(source.y, destination.y)
        else:
            super().copy(source, destination)

    def same(self, left, right):
        if not isinstance(left, Tile):
            return super().same(left, right)
        return self.same_tile(left, right)

    @contextmanager
    def same_tile(self, left, right):
        with self.same(left.x, right.x):
            with self.same(left.y, right.y):
                yield

    def add(self, cell, delta):
        if isinstance(cell, Tile):
            if abs(delta) == self.width:
                self.add(cell.y, delta // self.width)
            elif abs(delta) == 1:
                self.add(cell.x, delta)
            else:
                raise ValueError("expected a cardinal step")
        else:
            super().add(cell, delta)

    def add_from(self, source, destination):
        if isinstance(destination, Tile):
            for step in (1, -1, self.width, -self.width):
                with self.equal(source, step):
                    self.add(destination, step)
        else:
            super().add_from(source, destination)


def traversal(stride, forward, lanes):
    """Emit a relative tape walk starting and ending on an index lane."""
    bf = Emitter()
    if forward:
        bf.emit("[")
        bf.add(0, -1)
        bf.add(1, 1)
        for lane in (0, *lanes):
            bf.transfer(lane, lane + stride)
        bf.go(stride)
        bf.emit("]")
    else:
        bf.go(1 - stride)
        bf.emit("[")
        bf.add(1 - stride, -1)
        for lane in lanes:
            bf.transfer(lane, lane - stride)
        bf.go(1 - 2 * stride)
        bf.emit("]")
        # The last loop condition is checked from the previous header.
        bf.pointer = 1 - stride
        bf.go(0)
    return "".join(bf.code)


class SegmentedBytes:
    """Packed byte planes with a shared three-lane traversal workspace."""

    def __init__(self, bf, width, height, planes=1, *, deferred=False):
        self.bf = bf
        self.planes = planes
        self.entry = planes + 3
        self.stride = self.entry * (width + 1)
        self.width = width
        self.height = height
        if not deferred:
            self.allocate()

    def allocate(self):
        self.base = self.bf.cells(self.stride * (self.height + 1)) + self.stride

    def plane(self, lane):
        return MapPlane(self, lane)

    def at(self, index, lane=0):
        row, col = divmod(index, self.width)
        return self.base + row * self.stride + self.entry * (col + 1) + lane

    def load(self, values):
        self.plane(0).load(values)

    def access(self, position, value=None, *, read=False, lane=0):
        bf = self.bf
        stride, entry = self.stride, self.entry
        start = self.planes
        local = Emitter()
        local.transfer(-1, entry)
        local.transfer(2, entry + 2)
        local.go(entry)
        enter = "".join(local.code)
        # Selected payload passes between the horizontal and row walkers.
        local = Emitter()
        selected = lane - start
        if read:
            with local.loop(selected):
                local.add(selected, -1)
                local.add(0, 1)
                local.add(2, 1)
            local.transfer(0, selected)
        else:
            local.clear(selected)
            local.transfer(2, selected)
        local.go(0)
        operate = "".join(local.code)
        if value is not None and not read:
            bf.copy(value, self.base + start + 2)
        bf.copy(position.x, self.base + start - 1)
        bf.copy(position.y, self.base + start)
        bf.go(self.base + start)
        bf.emit(traversal(stride, True, (-1, 2)))
        bf.emit(enter)
        bf.emit(traversal(entry, True, (2,)))
        bf.emit(operate)
        bf.emit(traversal(entry, False, (2,) if read else ()))
        if read:
            bf.emit(">>[-" + "<" * entry + "+" + ">" * entry + "]<<")
        bf.emit("<" * entry)
        bf.emit(traversal(stride, False, (2,) if read else ()))
        if read:
            bf.clear(value)
            bf.transfer(self.base + start + 2, value)

    def read(self, position, result):
        self.access(position, result, read=True)

    def write(self, position, value):
        self.access(position, value)

    def clear_at(self, position):
        self.access(position)


@dataclass(frozen=True)
class MapPlane:
    store: SegmentedBytes
    lane: int

    def at(self, index):
        return self.store.at(index, self.lane)

    def load(self, values):
        for index, value in enumerate(values):
            self.store.bf.set(self.at(index), value)

    def read(self, position, result):
        self.store.access(position, result, read=True, lane=self.lane)

    def write(self, position, value):
        self.store.access(position, value, lane=self.lane)

    def clear_at(self, position):
        self.store.access(position, lane=self.lane)


class TileColumns:
    """Store each half of a tile in a byte-indexed screen-column table."""

    def __init__(self, bf, width):
        self.x, self.y = (IndexedBytes(bf, [0] * width) for _ in range(2))

    def at(self, column):
        return Tile(self.x.base + 4 * column, self.y.base + 4 * column)

    def write(self, column, tile):
        self.x.write(column, tile.x)
        self.y.write(column, tile.y)
