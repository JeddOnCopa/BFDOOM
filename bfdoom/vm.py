"""Generic eight-instruction Brainfuck compiler and virtual machine."""

from dataclasses import dataclass

COMMANDS = b"><+-.,[]"


@dataclass
class Instruction:
    op: str
    arg: object = None


@dataclass(frozen=True)
class RawProgram:
    code: bytes
    jumps: dict[int, int]

    def __len__(self):
        return len(self.code)


def compile_raw(code):
    stack = []
    jumps = {}
    for index, opcode in enumerate(code):
        if opcode == 91:
            stack.append(index)
        elif opcode == 93:
            if not stack:
                raise ValueError("unmatched ]")
            opening = stack.pop()
            jumps[opening] = index + 1
            jumps[index] = opening + 1
    if stack:
        raise ValueError("unmatched [")
    return RawProgram(code, jumps)


def compile_source(source: bytes, *, optimize: bool = True) -> list[Instruction] | RawProgram:
    code = bytes(byte for byte in source if byte in COMMANDS)
    if not optimize:
        return compile_raw(code)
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
            while index < len(code) and chr(code[index]) in family:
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


def run_raw(program, read, write, tape_size, max_steps, on_finish=None, on_ready=None):
    """Dispatch each of the original eight instructions exactly once per step."""
    code, jumps = program.code, program.jumps
    tape = bytearray(tape_size)
    if on_ready is not None:
        on_ready()
    pc = pointer = steps = 0
    end = len(code)
    while pc < end:
        if max_steps is not None:
            steps += 1
            if steps > max_steps:
                raise RuntimeError("instruction budget exhausted")
        opcode = code[pc]
        pc += 1
        if opcode == 62:
            pointer += 1
            if pointer >= tape_size:
                raise IndexError("Brainfuck tape bounds")
        elif opcode == 60:
            pointer -= 1
            if pointer < 0:
                raise IndexError("Brainfuck tape bounds")
        elif opcode == 43:
            tape[pointer] = (tape[pointer] + 1) & 255
        elif opcode == 45:
            tape[pointer] = (tape[pointer] - 1) & 255
        elif opcode == 46:
            write(tape[pointer])
        elif opcode == 44:
            value = read()
            tape[pointer] = 0 if value is None else value
        elif (opcode == 91 and not tape[pointer]) or (opcode == 93 and tape[pointer]):
            pc = jumps[pc - 1]
    if on_finish is not None:
        on_finish(pointer, steps)
    return tape


def run(program, read, write, *, tape_size=30_000, max_steps=None, on_finish=None, on_ready=None):
    """Run with byte callbacks and optional final pointer/budget diagnostics."""
    if isinstance(program, RawProgram):
        return run_raw(program, read, write, tape_size, max_steps, on_finish, on_ready)
    tape = bytearray(tape_size)
    if on_ready is not None:
        on_ready()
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
    if on_finish is not None:
        on_finish(pointer, steps)
    return tape
