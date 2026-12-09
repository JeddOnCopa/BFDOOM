"""Terminal and stream adapters for the generic Brainfuck VM."""

import argparse
from contextlib import contextmanager
from pathlib import Path
import os
import sys

from .vm import compile_source, run


@contextmanager
def terminal_input():
    if os.name == "nt":
        import msvcrt

        def read():
            key = msvcrt.getch()
            if key in (b"\x00", b"\xe0"):
                msvcrt.getch()
                return 10
            if key == b"\x03":
                raise KeyboardInterrupt
            return key[0]

        yield read
    else:
        import termios
        import tty

        descriptor = sys.stdin.fileno()
        previous = termios.tcgetattr(descriptor)
        try:
            tty.setcbreak(descriptor)
            def read():
                data = os.read(descriptor, 1)
                return data[0] if data else None

            yield read
        finally:
            termios.tcsetattr(descriptor, termios.TCSADRAIN, previous)


@contextmanager
def terminal_output():
    if os.name != "nt":
        yield True
        return

    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.GetStdHandle.argtypes = [wintypes.DWORD]
    kernel.GetStdHandle.restype = wintypes.HANDLE
    kernel.GetConsoleMode.argtypes = [wintypes.HANDLE, ctypes.POINTER(wintypes.DWORD)]
    kernel.SetConsoleMode.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    handle = kernel.GetStdHandle(-11 & 0xFFFFFFFF)
    mode = wintypes.DWORD()
    enabled = bool(kernel.GetConsoleMode(handle, ctypes.byref(mode))
                   and kernel.SetConsoleMode(handle, mode.value | 4))
    try:
        yield enabled
    finally:
        if enabled:
            kernel.SetConsoleMode(handle, mode)


def stream_byte(stream):
    data = stream.read(1)
    return data[0] if data else None


def main():
    parser = argparse.ArgumentParser(description="Run a Brainfuck program.")
    parser.add_argument("source", type=Path, nargs="?",
                        default=Path(__file__).resolve().parents[1] / "doom.bf")
    parser.add_argument("--raw", action="store_true", help="use byte streams without screen clearing")
    args = parser.parse_args()
    program = compile_source(args.source.read_bytes())
    output = sys.stdout.buffer

    if args.raw or not (sys.stdin.isatty() and sys.stdout.isatty()):
        def read_stream():
            output.flush()
            return stream_byte(sys.stdin.buffer)

        run(program, read_stream, lambda byte: output.write(bytes([byte])))
        output.flush()
        return

    try:
        with terminal_input() as read_key, terminal_output() as ansi:
            pending = bytearray()

            def write(byte):
                if byte == 12:
                    pending.extend(b"\x1b[H\x1b[2J" if ansi else b"\r\n")
                elif byte == 10 and os.name == "nt":
                    pending.extend(b"\r\n")
                else:
                    pending.append(byte)

            def flush():
                output.write(pending)
                output.flush()
                pending.clear()

            def read():
                flush()
                return read_key()

            run(program, read, write)
            flush()
    except KeyboardInterrupt:
        pass


if __name__ == "__main__":
    main()
