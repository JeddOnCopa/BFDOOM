"""Exercise the native adapter on a Linux PTY with a synthetic CSI-u client."""

import argparse
import errno
import fcntl
import os
from pathlib import Path
import pty
import select
import signal
import struct
import subprocess
import termios
from time import monotonic


def check(executable, source, seconds, interrupt):
    master, slave = pty.openpty()
    process = None
    try:
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 120, 0, 0))
        original = termios.tcgetattr(slave)
        process = subprocess.Popen(
            [str(executable), "--live", "--metrics", "--sensitivity", "2", str(source)],
            stdin=slave, stdout=slave, stderr=subprocess.PIPE, start_new_session=True,
        )
        transcript = bytearray()

        def pump(seconds):
            if select.select([master], [], [], max(0, seconds))[0]:
                try:
                    transcript.extend(os.read(master, 65536))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise

        def expect(marker):
            deadline = monotonic() + 15
            while marker not in transcript and monotonic() < deadline:
                pump(min(0.1, deadline - monotonic()))
                if process.poll() is not None:
                    while select.select([master], [], [], 0)[0] and marker not in transcript:
                        pump(0)
                    break
            if marker not in transcript:
                raise AssertionError(f"missing {marker!r}: {transcript[-1200:]!r}")

        expect(b"\x1b[?u\x1b[c")
        os.write(master, b"\x1b[?0u\x1b[?1;0c")
        expect(b"\x1b[?25l")
        expect(b"BFDOOM")
        # W down, two mouse moves, a brief click, then W up. No Enter.
        os.write(master, b"\x1b[119;1:1u\x1b[<35;10;5M\x1b[<35;14;5M\x1b[<0;14;5M\x1b[<0;14;5m")
        expect(b"ANGLE 8")
        expect(b"MAG 5")
        os.write(master, b"\x1b[119;1:3u")
        os.write(master, b"\x1b[O")
        expect(b"PAUSED")
        # Resuming requires focus and an Escape press. Test resize during play.
        os.write(master, b"\x1b[I\x1b[27;1:1u\x1b[27;1:3u")
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 9, 40, 0, 0))
        process.send_signal(signal.SIGWINCH)
        expect(b"Enlarge terminal")
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 50, 120, 0, 0))
        process.send_signal(signal.SIGWINCH)
        if seconds >= 60:
            # Park along the south wall, beyond the first map's patrol rows.
            os.write(master, b"\x1b[100;1:1u")
            settling = monotonic() + 1.8
            while monotonic() < settling and process.poll() is None:
                pump(min(0.1, settling - monotonic()))
            os.write(master, b"\x1b[100;1:3u")
        start = monotonic()
        deadline = start + seconds
        next_input = start
        first_frame = len(transcript)
        # Keep exercising the input path throughout long runs without walking
        # into enemies. The initial check already exercises W and mouse motion.
        activity = (
            b"\x1b[101;1:1u\x1b[<35;20;5M\x1b[<35;22;5M",
            b"\x1b[101;1:3u\x1b[<0;22;5M\x1b[<0;22;5m",
            b"\x1b[113;1:1u\x1b[114;1:1u\x1b[114;1:3u",
            b"\x1b[113;1:3u",
        )
        batches = 0
        while monotonic() < deadline and process.poll() is None:
            now = monotonic()
            if now >= next_input:
                os.write(master, activity[batches % len(activity)])
                batches += 1
                next_input = now + 0.25
            pump(min(0.1, deadline - now, next_input - now))
        elapsed = monotonic() - start
        assert elapsed >= seconds and process.poll() is None, "session ended during measurement"
        frames = transcript.count(b"BFDOOM", first_frame)
        assert frames > 0, "PTY received no frames during the measurement"
        print(f"pty_seconds={elapsed:.3f} pty_frames={frames} pty_fps={frames / max(elapsed, 0.001):.2f} input_batches={batches}")
        if interrupt == "signal":
            process.send_signal(signal.SIGINT)
        elif interrupt == "key":
            os.write(master, b"\x03")
        else:
            os.write(master, b"\x1b[120;1:1u")
        expect(b"\x1b[?1049l")
        expect(b"\x1b[<1u")
        _, metrics = process.communicate(timeout=5)
        if process.returncode != 0:
            raise AssertionError(metrics.decode(errors="replace"))
        assert b"live_frames=" in metrics
        assert termios.tcgetattr(slave) == original
        print(metrics.decode(), end="")
    finally:
        if process is not None and process.poll() is None:
            process.kill()
            process.communicate()
        os.close(master)
        os.close(slave)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--source", type=Path, default=Path("realtime.bf"))
    parser.add_argument("--seconds", type=float, default=0.25)
    parser.add_argument("--interrupt", choices=("key", "signal", "quit"), default="key")
    args = parser.parse_args()
    if args.seconds <= 0:
        parser.error("--seconds must be positive")
    check(args.executable.resolve(), args.source.resolve(), args.seconds, args.interrupt)


if __name__ == "__main__":
    main()
