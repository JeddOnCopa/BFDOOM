import io
import os
import sys
import tempfile
import unittest
from contextlib import nullcontext
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import Mock, patch

from bfdoom import __main__ as cli


class TerminalBuffer(io.BytesIO):
    def __init__(self):
        super().__init__()
        self.flushed = []

    def flush(self):
        self.flushed.append(self.getvalue())


class TerminalTests(unittest.TestCase):
    def test_interactive_frames_flush_before_each_key(self):
        newline = b"\r\n" if os.name == "nt" else b"\n"
        # Emit FF, LF, read and echo one key, then repeat.
        source = b"++++++++++++. --.,. [-]++++++++++++. --.,."
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "frames.bf"
            path.write_bytes(source)
            for ansi in (True, False):
                with self.subTest(ansi=ansi):
                    output = TerminalBuffer()
                    prefix = (b"\x1b[H\x1b[2J" if ansi else b"\r\n") + newline
                    checked = []

                    def read():
                        expected = prefix if not checked else prefix + b"a" + prefix
                        self.assertEqual(output.flushed[-1], expected)
                        checked.append(expected)
                        return ord("a" if len(checked) == 1 else "b")

                    terminal_in = SimpleNamespace(isatty=lambda: True)
                    terminal_out = SimpleNamespace(isatty=lambda: True, buffer=output)
                    with (
                        patch.object(cli.sys, "stdin", terminal_in),
                        patch.object(cli.sys, "stdout", terminal_out),
                        patch.object(cli.sys, "argv", ["bfdoom", str(path)]),
                        patch.object(cli, "terminal_input", return_value=nullcontext(read)),
                        patch.object(cli, "terminal_output", return_value=nullcontext(ansi)),
                    ):
                        cli.main()
                    self.assertEqual(len(checked), 2)
                    self.assertEqual(output.getvalue(), prefix + b"a" + prefix + b"b")
                    self.assertEqual(output.flushed[-1], output.getvalue())

    def test_windows_keyboard_consumes_extended_key_and_handles_interrupt(self):
        read_byte = Mock(side_effect=[b"\xe0", b"H", b"f", b"\x03"])
        with (
            patch.object(cli.os, "name", "nt"),
            patch.dict(sys.modules, {"msvcrt": SimpleNamespace(getch=read_byte)}),
            cli.terminal_input() as read,
        ):
            self.assertEqual(read(), 10)
            self.assertEqual(read(), ord("f"))
            with self.assertRaises(KeyboardInterrupt):
                read()
        self.assertEqual(read_byte.call_count, 4)
