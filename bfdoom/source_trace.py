"""Count original opcodes without folding loops, using same-op spans."""

from itertools import groupby


def trace_source(source, commands):
    code = []
    jumps = {}
    stack = []
    for op, group in groupby(source):
        length = sum(1 for _ in group)
        if op in b"><+-":
            code.append((op, length))
        else:
            for _ in range(length):
                if op == ord("["):
                    stack.append(len(code))
                elif op == ord("]"):
                    opening = stack.pop()
                    jumps[opening] = len(code) + 1
                    jumps[len(code)] = opening + 1
                code.append((op, 1))

    pc = pointer = high = executed = last_frame = 0
    tape = bytearray(30_000)
    inputs = iter(commands)
    intervals = []
    output = bytearray()
    while pc < len(code):
        op, length = code[pc]
        pc += 1
        executed += length
        if op == 62:
            pointer += length
            high = max(high, pointer)
        elif op == 60:
            pointer -= length
            if pointer < 0:
                raise IndexError("Brainfuck tape bounds")
        elif op == 43:
            tape[pointer] = (tape[pointer] + length) & 255
        elif op == 45:
            tape[pointer] = (tape[pointer] - length) & 255
        elif op == 46:
            output.append(tape[pointer])
            if tape[pointer] == 10 and output.endswith(b"X quit\n"):
                intervals.append(executed - last_frame)
                last_frame = executed
        elif op == 44:
            tape[pointer] = next(inputs, 0)
        elif (op == 91 and not tape[pointer]) or (op == 93 and tape[pointer]):
            pc = jumps[pc - 1]
    return executed, high + 1, intervals, bytes(output)
