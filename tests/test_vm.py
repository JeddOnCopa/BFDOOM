import unittest

from bfdoom.emitter import Emitter, IndexedBytes
from bfdoom.vm import compile_source, run


def execute(program, commands=b""):
    inputs = iter(commands)
    output = bytearray()
    run(program, lambda: next(inputs, None), output.append)
    return bytes(output)


class VirtualMachineTests(unittest.TestCase):
    def test_wrapping_io_and_eof(self):
        for optimize in (False, True):
            program = compile_source(b"-.+.,.+.,.", optimize=optimize)
            self.assertEqual(execute(program, bytes([255])), bytes([255, 0, 255, 0, 0]))

    def test_nested_loops_and_linear_transfer(self):
        code = b"++[>+++[>++<-]<-]>>.[->+>++<<]>.>."
        for optimize in (False, True):
            self.assertEqual(execute(compile_source(code, optimize=optimize)), bytes([12, 12, 24]))

    def test_syntax_and_intermediate_bounds(self):
        for source in (b"[+", b"+]"):
            with self.assertRaises(ValueError):
                compile_source(source)
        for source in (b"<>", b"+[<+>-]", b">><<"):
            for optimize in (False, True):
                with self.assertRaises(IndexError):
                    run(compile_source(source, optimize=optimize), lambda: None, lambda byte: None,
                        tape_size=2)
        execute(compile_source(b"[<+>-]"))

    def test_budget(self):
        with self.assertRaisesRegex(RuntimeError, "budget"):
            run(compile_source(b"+[]"), lambda: None, lambda byte: None, max_steps=100)


class EmitterTests(unittest.TestCase):
    def test_indexed_reads_preserve_values_and_trail(self):
        bf = Emitter()
        index, result = bf.cells(), bf.cells()
        values = [255, 0, 17, 66]
        data = IndexedBytes(bf, values)
        order = [3, 0, 1, 3, 2, 0]
        for key in order:
            bf.set(index, key)
            data.read(index, result)
            bf.output(result)
            bf.output(index)
        expected = bytes(byte for key in order for byte in (values[key], key))
        for optimize in (False, True):
            self.assertEqual(execute(compile_source(bf.source(), optimize=optimize)), expected)
