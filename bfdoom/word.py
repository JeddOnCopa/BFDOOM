"""Unsigned two-byte emitters with wrapping modulo 65536."""

from contextlib import contextmanager

from .fixed import FixedMath


class WordMath(FixedMath):
    """Words use low byte then high byte. Operands must be disjoint.

    Scratch is lexical and cleared by Emitter. Operations start at any
    known pointer and leave it at the emitter's recorded location.
    """

    def add_constant(self, word, delta):
        """Add a signed constant, preserving neighbors."""
        bf = self.bf
        high, low = divmod(delta, 256)
        bf.add(word + 1, high)
        if not low:
            return
        # Small negative offsets use a borrow instead of testing a large sum.
        adjustment = low if low <= 128 else low - 256
        if adjustment < 0:
            bf.add(word + 1, 1)
        with bf.scratch(2) as limit:
            crossing = limit + 1
            bf.set(limit, abs(adjustment))
            if adjustment > 0:
                bf.add(word, adjustment)
            self.less(word, limit, crossing)
            with bf.nonzero(crossing):
                bf.add(word + 1, 1 if adjustment > 0 else -1)
            if adjustment < 0:
                bf.add(word, adjustment)

    def signed_add_byte(self, word, value):
        """Add an 8-bit two's-complement displacement."""
        bf = self.bf
        with bf.scratch(2) as magnitude:
            negative = magnitude + 1
            self.signed_byte(value, magnitude, negative)
            with bf.zero(negative):
                self.add_byte(word, magnitude)
            with bf.nonzero(negative):
                self.add_byte(word, magnitude, subtract=True)

    def scale_byte(self, value, constant, result):
        """Zero-extend a byte multiplied by a nonnegative constant."""
        bf = self.bf
        with bf.scratch(3) as factor:
            count = factor + 2
            self.word(result, 0)
            self.word(factor, constant)
            bf.copy(value, count)
            with bf.loop(count):
                bf.add(count, -1)
                self.add(result, factor)

    def index(self, column, row, width, result):
        self.scale_byte(row, width, result)
        self.add_byte(result, column)

    @contextmanager
    def zero_word(self, word):
        with self.bf.zero(word):
            with self.bf.zero(word + 1):
                yield

    @contextmanager
    def same_word(self, left, right):
        with self.bf.same(left + 1, right + 1):
            with self.bf.same(left, right):
                yield
