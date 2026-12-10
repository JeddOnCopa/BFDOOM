import unittest

from tools.bfvm_compare import SWEEP_SETUP, summarized, validate_sweep


class RenderBenchmarkTests(unittest.TestCase):
    def test_sweep_requires_every_heading_in_order(self):
        headings = [0] * len(SWEEP_SETUP) + list(range(256))
        output = b"".join(f"\x0cHP 5  DIR E  ANGLE {heading}\n".encode()
                          for heading in headings)
        validate_sweep(output)
        with self.assertRaisesRegex(AssertionError, "256 headings"):
            validate_sweep(output.rsplit(b"\x0c", 1)[0])
        with self.assertRaisesRegex(AssertionError, "256 headings"):
            validate_sweep(output.replace(b"ANGLE 128\n", b"ANGLE 127\n"))
        with self.assertRaisesRegex(AssertionError, "stay in the intro"):
            validate_sweep(output + b"DEFEAT\n")

    def test_heading_summary_excludes_setup_and_preserves_angle_order(self):
        samples = list(range(256, 0, -1))
        metrics = summarized({"frame_ns": [99_000_000] * len(SWEEP_SETUP) + samples}, "render-256")
        self.assertEqual(metrics["frames"], 256)
        self.assertEqual(metrics["angle_frame_ns"], samples)
        self.assertEqual(metrics["median_ms"], 128.5 / 1e6)
        self.assertEqual(metrics["max_ms"], 256 / 1e6)
        with self.assertRaisesRegex(AssertionError, "unexpected number"):
            summarized({"frame_ns": samples}, "render-256")
