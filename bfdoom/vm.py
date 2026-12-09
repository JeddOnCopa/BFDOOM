"""Generic eight-instruction Brainfuck compiler and virtual machine."""

from dataclasses import dataclass

COMMANDS = b"><+-.,[]"


@dataclass
class Instruction:
    op: str
    arg: object = None


def compile_source(source: bytes, *, optimize: bool = True) -> list[Instruction]:
    code = bytes(byte for byte in source if byte in COMMANDS)
    program = []
    brackets = []
    index = 0
    while index < len(code):
        op = chr(code[index])
        index += 1
        if op in "<>+-":
            family = "<>" if op in "<>" else "+-"
            delta = 1 if op in ">+" else -1
            low, high = min(0, delta), max(0, delta)
            while optimize and index < len(code) and chr(code[index]) in family:
                delta += 1 if code[index] in b">+" else -1
                low, high = min(low, delta), max(high, delta)
                index += 1
            program.append(Instruction("move", (delta, low, high)) if family == "<>"
                           else Instruction("add", delta))
        elif op == "[":
            brackets.append(len(program))
            program.append(Instruction(op))
        elif op == "]":
            if not brackets:
                raise ValueError("unmatched ]")
            start = brackets.pop()
            program[start].arg = len(program) + 1
            program.append(Instruction(op, start + 1))
            if optimize:
                offset = low = high = 0
                changes = {}
                for body_index in range(start + 1, len(program) - 1):
                    item = program[body_index]
                    if item.op == "move":
                        delta, left, right = item.arg
                        low, high = min(low, offset + left), max(high, offset + right)
                        offset += delta
                    elif item.op == "add":
                        changes[offset] = changes.get(offset, 0) + item.arg
                    else:
                        break
                else:
                    if offset == 0 and changes.get(0, 0) % 256 == 255:
                        targets = tuple((i, n) for i, n in changes.items() if i and n % 256)
                        program[start:] = [Instruction("linear", (low, high, targets))]
        else:
            program.append(Instruction(op))
    if brackets:
        raise ValueError("unmatched [")
    return program


def run(program, read, write, *, tape_size=30_000, max_steps=None):
    """Run with byte callbacks. EOF is None and is stored as zero."""
    tape = bytearray(tape_size)
    pc = pointer = steps = 0
    while pc < len(program):
        if max_steps is not None:
            steps += 1
            if steps > max_steps:
                raise RuntimeError("instruction budget exhausted")
        item = program[pc]
        op, arg = item.op, item.arg
        pc += 1
        if op == "add":
            tape[pointer] = (tape[pointer] + arg) & 255
        elif op == "move":
            delta, low, high = arg
            if pointer + low < 0 or pointer + high >= tape_size:
                raise IndexError("Brainfuck tape bounds")
            pointer += delta
        elif op == "linear":
            count = tape[pointer]
            if count:
                low, high, targets = arg
                if pointer + low < 0 or pointer + high >= tape_size:
                    raise IndexError("Brainfuck tape bounds")
                for offset, factor in targets:
                    address = pointer + offset
                    tape[address] = (tape[address] + count * factor) & 255
                tape[pointer] = 0
        elif op == ".":
            write(tape[pointer])
        elif op == ",":
            value = read()
            tape[pointer] = 0 if value is None else value
        elif op == "[":
            if not tape[pointer]:
                pc = arg
        elif op == "]":
            if tape[pointer]:
                pc = arg
    return tape
