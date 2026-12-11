import math
import unittest

from bfdoom.perspective import FOVS, focal_length, plane_angles, vertical_fov


class LensTests(unittest.TestCase):
    def test_lens_and_effective_aspect(self):
        self.assertAlmostEqual(focal_length(320, 90), 160)
        self.assertAlmostEqual(vertical_fov(90, 16 / 10), 64.0107664)
        self.assertAlmostEqual(vertical_fov(90, 16 / 9), 58.7155071)
        for fov in FOVS:
            angles = plane_angles(33, fov)
            self.assertEqual(angles, tuple(-angle for angle in reversed(angles)))
            self.assertEqual(angles[16], 0)
            for ray, angle in enumerate(angles):
                expected = math.degrees(math.atan((2 * (ray + 0.5) / 33 - 1)
                                                 * math.tan(math.radians(fov / 2))))
                self.assertLessEqual(abs(expected - angle * 360 / 256), 360 / 512)

    def test_invalid_fov(self):
        for fov in (0, 59, 91, 111, 120, 255):
            with self.assertRaises(ValueError):
                plane_angles(33, fov)
