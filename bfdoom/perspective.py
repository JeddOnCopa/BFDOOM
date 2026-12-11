"""Perspective & Scale. Python constructs constants and emits Brainfuck."""

from math import atan, degrees, radians, tan

from .beyond import BeyondCampaign, WORLDS, layout
from .visual import SCENARIOS, VisualCampaign


FOVS = (60, 75, 90, 100, 110)
DEFAULT_FOV = 90
RAY_COUNT = 33
VIEW_ASPECT = 320 / 188


def validate_fov(fov):
    if fov not in FOVS:
        raise ValueError("Perspective FOV must be 60, 75, 90, 100 or 110 degrees")


def focal_length(width, fov):
    validate_fov(fov)
    return width / (2 * tan(radians(fov) / 2))


def vertical_fov(fov, aspect=VIEW_ASPECT):
    return degrees(2 * atan(1 / (2 * focal_length(1, fov) * aspect)))


def plane_angles(width, fov):
    focus = focal_length(width, fov)
    return tuple(round(atan((column + 0.5 - width / 2) / focus) * 128 / radians(180))
                 for column in range(width))


LAB = layout(32, 32, (4, 16),
             ((7, 16, "A"), (14, 13, "K"), (18, 16, "D"), (9, 17, "G"),
              (11, 17, "C"), (28, 16, "X")),
             (("E", 9, 15), ("S", 12, 17), ("Z", 22, 16)),
             ((13, 8, 13, 12), (13, 19, 13, 25), (18, 10, 18, 15),
              (18, 17, 18, 23), (25, 12, 25, 15), (25, 17, 25, 20)))


class PerspectiveCampaign(VisualCampaign):
    def __init__(self, levels, fov=DEFAULT_FOV):
        validate_fov(fov)
        BeyondCampaign.__init__(self, levels, fov)

    def camera_offsets(self, fov):
        return plane_angles(self.view_width, fov)


def generate_perspective(mode="hybrid", scenario="sandbox", fov=DEFAULT_FOV):
    validate_fov(fov)
    levels = (LAB,) if scenario == "lab" else SCENARIOS[scenario]
    game = BeyondCampaign(levels) if mode == "classic" else PerspectiveCampaign(levels, fov)
    game.packet_loop()
    return game.bf.source()
