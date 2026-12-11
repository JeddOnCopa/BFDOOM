import unittest

from bfdoom.emitter import Emitter
from bfdoom.vm import compile_source
from bfdoom.word import WordMath
from tests.test_realtime import play


def word(tape, at):
    return tape[at] + 256 * tape[at + 1]


VALUES = (0, 1, 127, 128, 254, 255, 256, 257, 511, 512, 1023, 1024, 4095, 4096, 65535)


class WordTests(unittest.TestCase):
    def test_wrap_order_copy_and_temporaries(self):
        bf = Emitter()
        math = WordMath(bf)
        before = bf.cells()
        a, b, other = (bf.cells(2) for _ in range(3))
        less, same, zero, after = (bf.cells() for _ in range(4))
        end = bf.next_cell
        bf.set(before, 73)
        bf.set(after, 91)
        expected = bytearray()
        for value in VALUES:
            math.word(a, value)
            math.copy_word(a, other)
            math.word(b, 256)
            math.less_word(a, b, less)
            bf.clear(same)
            with math.same_word(a, other):
                bf.set(same, 1)
            bf.clear(zero)
            with math.zero_word(a):
                bf.set(zero, 1)
            math.add_constant(a, 1)
            math.add_constant(other, -1)
            for cell in (a, a + 1, other, other + 1, less, same, zero):
                bf.output(cell)
            expected.extend(((value + 1) % 65536).to_bytes(2, "little"))
            expected.extend(((value - 1) % 65536).to_bytes(2, "little"))
            expected.extend((value < 256, 1, value == 0))
        output, tape, pointer = play(compile_source(bf.source()), b"")
        self.assertEqual(output, expected)
        self.assertEqual(pointer, bf.pointer)
        self.assertEqual((tape[before], tape[after]), (73, 91))
        self.assertEqual(set(tape[end:]), {0})

    def test_word_sum_subtraction_and_index(self):
        bf = Emitter()
        math = WordMath(bf)
        a, b = bf.cells(2), bf.cells(2)
        col, row = bf.cells(), bf.cells()
        for left, right in ((255, 1), (256, 1), (65535, 512), (0, 65535)):
            math.word(a, left)
            math.word(b, right)
            math.add(a, b)
            bf.output(a)
            bf.output(a + 1)
            math.add(a, b, subtract=True)
            bf.output(a)
            bf.output(a + 1)
        bf.set(col, 31)
        bf.set(row, 31)
        math.index(col, row, 32, a)
        output, tape, _ = play(compile_source(bf.source()), b"")
        self.assertEqual(output, b"".join(
            v.to_bytes(2, "little") for v in (256, 255, 257, 256, 511, 65535, 65535, 0)))
        self.assertEqual(word(tape, a), 1023)
