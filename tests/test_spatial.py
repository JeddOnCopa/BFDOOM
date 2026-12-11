import unittest

from bfdoom.spatial import SegmentedBytes, SpatialEmitter, Tile
from bfdoom.vm import compile_source, run_raw
from tests.test_realtime import play


class SpatialTests(unittest.TestCase):
    def test_rectangular_tables_do_not_alias_or_leave_trails(self):
        for width, height in ((16, 32), (32, 16), (24, 32), (32, 24)):
            with self.subTest(width=width, height=height):
                bf = SpatialEmitter(width)
                pos = Tile(bf.cells(), bf.cells())
                value, result = bf.cells(), bf.cells()
                table = SegmentedBytes(bf, width, height)
                entries = (0, 255, 256, width * height - 1)
                for index, byte in zip(entries, b"ABCD"):
                    bf.set(pos, index)
                    bf.set(value, byte)
                    table.write(pos, value)
                for index in reversed(entries):
                    bf.set(pos, index)
                    table.read(pos, result)
                    bf.output(result)
                    table.clear_at(pos)
                    table.read(pos, result)
                    bf.output(result)
                output, tape, _ = play(compile_source(bf.source()), b"")
                self.assertEqual(output, b"D\0C\0B\0A\0")
                self.assertEqual(set(tape[table.base - table.stride:]), {0})
                raw_output = bytearray()
                raw_pointer = []
                raw = run_raw(compile_source(bf.source(), optimize=False), lambda: None,
                              raw_output.append, 30_000, 20_000_000,
                              on_finish=lambda pointer, steps: raw_pointer.append(pointer))
                self.assertEqual((bytes(raw_output), bytes(raw), raw_pointer[0]),
                                 (output, tape, bf.pointer))
