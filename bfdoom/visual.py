"""Build the versioned hybrid stream and bounded 2.5D camera in Brainfuck."""

from .beyond import BeyondCampaign, WORLDS
from .combat import COMBAT_LEVELS


BOSS_ARENA = (COMBAT_LEVELS[-1][0], (11, 8),
              tuple(actor for actor in COMBAT_LEVELS[-1][2] if actor[0] == "Z"))
SCENARIOS = {"sandbox": (WORLDS["small"],), "benchmark": (WORLDS["medium"],),
             "campaign": COMBAT_LEVELS, "boss": (BOSS_ARENA,)}
PITCH_CENTER = 8
MAX_PITCH = 16
FEEDBACK = (b"Door locked. Find its key.\n", b"Shotgun not acquired.\n",
            b"Magazine empty. Press R to reload.\n", b"Reserve empty.\n", b"Reloading.\n")


class VisualCampaign(BeyondCampaign):
    scratch_capacity = 112
    solid_mask_fill = "d"
    sprite_catalog = {
        **BeyondCampaign.sprite_catalog,
        **{state: ("o", 7, BeyondCampaign.sprite_catalog[state][2]) for state in ("1", "2")},
    }

    def allocate_grid(self):
        self.pitch = self.bf.cells()
        self.hint = self.bf.cells()
        return super().allocate_grid()

    def load_level(self, number):
        super().load_level(number)
        self.bf.set(self.pitch, PITCH_CENTER)
        self.bf.clear(self.hint)

    def feedback(self, text):
        self.bf.set(self.hint, FEEDBACK.index(text) + 1)
        self.bf.set(self.message_clock, 120)

    def extra_packets(self, payload):
        super().extra_packets(payload)
        bf = self.bf
        with bf.equal(self.command, 138):
            bf.go(payload)
            bf.emit(",")
            with bf.zero(self.paused):
                # Codes 1..8 lower the view by 1..8 steps. Codes 9..16 raise it.
                for code in range(1, 17):
                    with bf.equal(payload, code):
                        step = -1 if code <= 8 else 1
                        limit = 0 if step < 0 else MAX_PITCH
                        with bf.scratch() as room:
                            for _ in range(code if step < 0 else code - 8):
                                bf.copy(self.pitch, room)
                                bf.add(room, -limit)
                                with bf.nonzero(room):
                                    bf.add(self.pitch, step)

    def pitch_parts(self, magnitude, down):
        with self.bf.scratch() as signed:
            self.bf.copy(self.pitch, signed)
            self.bf.add(signed, -PITCH_CENTER)
            self.math.signed_byte(signed, magnitude, down)

    def pose_camera(self):
        super().pose_camera()
        bf = self.bf
        with bf.scratch(4) as magnitude:
            down, rows, fraction = magnitude + 1, magnitude + 2, magnitude + 3
            self.pitch_parts(magnitude, down)
            self.math.split(magnitude, 2, rows, fraction)
            with bf.zero(down):
                with bf.loop(rows):
                    bf.add(rows, -1)
                    self.shift_column(1)
            with bf.nonzero(down):
                with bf.loop(rows):
                    bf.add(rows, -1)
                    self.shift_column(-1)

    def ray_hit(self, distance, speed):
        bf = self.bf
        with bf.nonzero(self.target):
            with bf.scratch(14) as height:
                limit, travel, unit, offset = height + 2, height + 4, height + 6, height + 8
                magnitude, down, rejected, ceiling = range(height + 10, height + 14)
                self.pitch_parts(magnitude, down)
                bf.set(ceiling, 16)
                self.math.mul_bytes(self.camera_height, speed, height)
                self.math.mul_bytes(ceiling, speed, limit)
                self.words.scale_byte(distance[1], 128, unit)
                self.words.scale_byte(distance[0], 8, offset)
                self.words.add(unit, offset)
                with bf.loop(magnitude):
                    bf.add(magnitude, -1)
                    self.words.add(travel, unit)
                with bf.zero(down):
                    self.words.add(height, travel)
                with bf.nonzero(down):
                    self.words.less_word(height, travel, rejected)
                    self.words.add(height, travel, subtract=True)
                with bf.nonzero(rejected):
                    bf.clear(self.target)
                self.words.less_word(limit, height, rejected)
                with bf.nonzero(rejected):
                    bf.clear(self.target)

    def __init__(self, levels):
        super().__init__(levels)

    def stamp_weapon(self, mask, glyph, x_shift=0, down=0, *, flash=False):
        super().stamp_weapon(mask, glyph.lower(), x_shift, down, flash=flash)

    def walls(self, surface, depth, slot):
        super().walls(surface, depth, slot)
        with self.bf.equal(surface, ord("#")):
            for band, radius in enumerate(self.heights()):
                with self.bf.equal(depth, band):
                    for row in range(self.view_height // 2 - radius, self.view_height // 2 + radius + 1):
                        self.bf.set(self.column_pixels + row, ord("WVBNWWWWW"[band]))

    def render(self):
        bf = self.bf
        for _, _, visible in self.last_seen:
            bf.clear(visible)
        self.draw_view()
        bf.literal(bytes((66, 70, 71, 1, self.view_width, self.view_height,
                          self.world_width, self.world_height)))
        for cell in (self.health, self.weapon, self.key, self.blocking, self.paused,
                     self.reloading, self.pitch, self.level, self.left):
            bf.output(cell)
        with bf.scratch(2) as magazine:
            reserve = magazine + 1
            for index, source in enumerate(((self.magazine, self.reserve),
                                            (self.shell_mag, self.shell_reserve))):
                with bf.equal(self.weapon, index):
                    bf.copy(source[0], magazine)
                    bf.copy(source[1], reserve)
            bf.output(magazine)
            bf.output(reserve)
        with bf.zero(self.message_clock):
            bf.clear(self.hint)
        bf.output(self.hint)
        for row in range(self.view_height):
            for col in range(self.view_width):
                bf.output(self.pixel(row, col))
                bf.output(self.inks[row].base + 4 * col)
        self.minimap()


def generate_visual(mode="hybrid", scenario="sandbox"):
    levels = SCENARIOS[scenario]
    if mode == "classic":
        game = BeyondCampaign(levels)
    else:
        game = VisualCampaign(levels)
    game.packet_loop()
    return game.bf.source()
