"""Portable Brainfuck arithmetic for little-endian wrapping Q8.8 words.

Operations are emitted at build time. Addresses and constants are Python
values; operands, signs, carries and results live on the Brainfuck tape.
"""


class FixedMath:
    def __init__(self, bf):
        self.bf = bf

    def word(self, address, raw):
        self.bf.set(address, raw & 255)
        self.bf.set(address + 1, (raw >> 8) & 255)

    def copy_word(self, source, target):
        self.bf.copy(source, target)
        self.bf.copy(source + 1, target + 1)

    def probe(self, value):
        """Set value+3 to its truth value, preserving the byte and pointer.

        The surrounding scratch cells at -1, +1, +2, +3 start at zero.
        """
        self.bf.go(value)
        self.bf.emit("[>+>>+<]<[-<<]>")

    def split(self, value, divisor, quotient, remainder):
        """Unsigned division by a nonzero compile-time byte."""
        if not 1 <= divisor <= 255:
            raise ValueError("divisor must fit in a nonzero byte")
        bf = self.bf
        bf.clear(quotient)
        with bf.scratch(6) as block:
            countdown, count = block + 1, block + 5
            bf.copy(value, count)
            bf.set(countdown, divisor)
            with bf.loop(count):
                bf.add(count, -1)
                bf.add(countdown, -1)
                self.probe(countdown)
                with bf.zero(countdown + 3):
                    bf.add(quotient, 1)
                    bf.set(countdown, divisor)
                bf.clear(countdown + 3)
            bf.set(remainder, divisor)
            with bf.loop(countdown):
                bf.add(countdown, -1)
                bf.add(remainder, -1)

    def less(self, left, right, result):
        bf = self.bf
        bf.clear(result)
        with bf.scratch(6) as block:
            value, remaining = block + 1, block + 5
            bf.copy(left, value)
            bf.copy(right, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                self.probe(value)
                with bf.zero(value + 3):
                    bf.set(result, 1)
                    bf.clear(remaining)
                with bf.consume_if(value + 3):
                    bf.add(value, -1)

    def signed_byte(self, raw, magnitude, negative):
        bf = self.bf
        with bf.scratch(2) as sign_boundary:
            current = sign_boundary + 1
            bf.set(sign_boundary, 127)
            self.less(sign_boundary, raw, negative)
            bf.copy(raw, magnitude)
            with bf.nonzero(negative):
                bf.copy(raw, current)
                bf.clear(magnitude)
                with bf.loop(current):
                    bf.add(current, -1)
                    bf.add(magnitude, -1)

    def add_byte(self, word, byte, subtract=False):
        bf = self.bf
        with bf.scratch(6) as block:
            low, remaining = block + 1, block + 5
            bf.copy(word, low)
            bf.copy(byte, remaining)
            with bf.loop(remaining):
                bf.add(remaining, -1)
                if not subtract:
                    bf.add(low, 1)
                self.probe(low)
                with bf.zero(low + 3):
                    bf.add(word + 1, -1 if subtract else 1)
                bf.clear(low + 3)
                if subtract:
                    bf.add(low, -1)
            bf.copy(low, word)

    def add(self, target, value, subtract=False):
        bf = self.bf
        with bf.scratch() as high:
            bf.copy(value + 1, high)
            self.add_byte(target, value, subtract)
            with bf.loop(high):
                bf.add(high, -1)
                bf.add(target + 1, -1 if subtract else 1)

    def mul_bytes(self, left, right, target):
        bf = self.bf
        self.word(target, 0)
        with bf.scratch() as count:
            bf.copy(left, count)
            with bf.loop(count):
                bf.add(count, -1)
                self.add_byte(target, right)

    def less_word(self, left, right, result):
        bf = self.bf
        self.less(left + 1, right + 1, result)
        with bf.same(left + 1, right + 1):
            self.less(left, right, result)

    def signed_magnitude(self, word, magnitude, negative):
        bf = self.bf
        with bf.scratch() as threshold:
            bf.set(threshold, 127)
            self.less(threshold, word + 1, negative)
            self.copy_word(word, magnitude)
            with bf.nonzero(negative):
                self.word(magnitude, 0)
                self.add(magnitude, word, subtract=True)
    def from_integer(self, source, target):
        self.bf.copy(source, target + 1)
        self.bf.clear(target)

    def to_integer(self, source, target):
        bf = self.bf
        with bf.scratch(2) as limit:
            negative = limit + 1
            bf.set(limit, 127)
            self.less(limit, source + 1, negative)
            bf.copy(source + 1, target)
            with bf.nonzero(negative):
                with bf.nonzero(source):
                    bf.add(target, 1)

    def signed_less(self, left, right, result):
        bf = self.bf
        with bf.scratch(3) as limit:
            negative_left, negative_right = limit + 1, limit + 2
            bf.set(limit, 127)
            self.less(limit, left + 1, negative_left)
            self.less(limit, right + 1, negative_right)
            bf.copy(negative_left, result)
            with bf.same(negative_left, negative_right):
                self.less_word(left, right, result)

    def multiply_q8_8(self, left, right, result):
        """Signed Q8.8 multiplication, truncating toward zero, wrapping."""
        bf = self.bf
        with bf.scratch(9) as lhs:
            rhs, product, negative_left, negative_right, negate = (
                lhs + 2, lhs + 4, lhs + 6, lhs + 7, lhs + 8,
            )
            self.signed_magnitude(left, lhs, negative_left)
            self.signed_magnitude(right, rhs, negative_right)
            self.mul_bytes(lhs, rhs, product)
            bf.copy(product + 1, result)
            bf.clear(result + 1)
            self.mul_bytes(lhs + 1, rhs, product)
            self.add(result, product)
            self.mul_bytes(lhs, rhs + 1, product)
            self.add(result, product)
            self.mul_bytes(lhs + 1, rhs + 1, product)
            bf.add_from(product, result + 1)
            bf.set(negate, 1)
            with bf.same(negative_left, negative_right):
                bf.clear(negate)
            with bf.nonzero(negate):
                self.copy_word(result, product)
                self.word(result, 0)
                self.add(result, product, subtract=True)
