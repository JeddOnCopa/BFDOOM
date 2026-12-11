"""Emit tick-driven presentation effects without changing campaign rules."""

from .emitter import IndexedBytes
from .glyph import GlyphCampaign, SPRITES
from .realtime import RealTimeCampaign

PISTOL = (".###.", ".###.", "#####", ".###.", "..##.", ".###.")
SHOTGUN = ("..###..", "..###..", ".#####.", ".#####.", "#######", "#######")
FLASH = (".#.#.", "#####", ".###.")

ACTORS = "ESTZ"
MOVING, ATTACKING, HURT, FALLEN = range(1, 5)


def actor_variant(actor, state):
    return chr(128 + ACTORS.index(actor) * 4 + state - 1)


def visual_masks():
    catalog = dict(SPRITES)
    for actor in ACTORS:
        glyph, ink, rest = SPRITES[actor]
        catalog[actor_variant(actor, MOVING)] = (
            glyph, ink, rest[:-2] + ("##.##", "#...#"),
        )
        catalog[actor_variant(actor, ATTACKING)] = (
            glyph, 4, rest[:3] + ("#####", "#####") + rest[5:],
        )
        catalog[actor_variant(actor, HURT)] = (
            glyph, 5, rest[:3] + (".###.", ".###.") + rest[5:],
        )
        catalog[actor_variant(actor, FALLEN)] = (
            glyph, 1, (".....", ".....", ".....", ".....", ".....", ".###.", "#####"),
        )
    for state in (1, 2):
        catalog[str(state)] = ("D", 3, ("#####", "#...#", "#####") + (".....",) * 4
                               if state == 1 else ("#####",) + (".....",) * 6)
    return catalog


class ImmersionCampaign(GlyphCampaign):
    visual_effects = True
    sprite_catalog = visual_masks()
    weapon_visuals = (("P", PISTOL), ("G", SHOTGUN))
    weapon_poses = (
        (0, 0, False), (1, 1, False), (0, 1, True),
        (0, 1, False), (2, 3, False), (-1, 2, False), (0, 3, False),
    )

    def allocate_grid(self):
        bf = self.bf
        self.flash, self.damage_flash, self.bob, self.opening = (bf.cells() for _ in range(4))
        self.opened_tile = self.position_cell()
        self.column_face, self.corpse_visible = bf.cells(), bf.cells()
        self.actor_fx = tuple((bf.cells(), bf.cells()) for _ in self.enemies)
        scratch = super().allocate_grid()
        self.ray_faces = IndexedBytes(bf, [0] * self.view_width)
        return scratch

    def load_level(self, number):
        super().load_level(number)
        for address in (self.flash, self.damage_flash, self.bob, self.opening,
                        *(cell for effect in self.actor_fx for cell in effect)):
            self.bf.clear(address)

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            for clock in (self.flash, self.damage_flash, self.opening,
                          *(duration for _, duration in self.actor_fx)):
                with bf.nonzero(clock):
                    bf.add(clock, -1)
        super().tick()

    def movement(self):
        bf = self.bf
        with bf.scratch(3) as old_x:
            old_y, changed = old_x + 1, old_x + 2
            bf.copy(self.x, old_x)
            bf.copy(self.y, old_y)
            super().movement()
            bf.set(changed, 1)
            with bf.same(old_x, self.x):
                with bf.same(old_y, self.y):
                    bf.clear(changed)
            with bf.zero(changed):
                for address in self.held[:4]:
                    with bf.nonzero(address):
                        bf.set(changed, 2)
                with bf.zero(changed):
                    bf.clear(self.bob)
            with bf.equal(changed, 1):
                bf.add(self.bob, 1)
                with bf.equal(self.bob, 16):
                    bf.clear(self.bob)

    def actor_effect(self, index, state, duration):
        phase, timer = self.actor_fx[index]
        self.bf.set(phase, state)
        self.bf.set(timer, duration)

    def notice(self, name):
        super().notice(name)
        bf = self.bf
        if name == "shot":
            bf.set(self.flash, 7)
        if name in ("hit", "kill"):
            for index in range(len(self.enemies)):
                with bf.equal(self.target, index + 1):
                    self.actor_effect(index, HURT if name == "hit" else FALLEN,
                                      10 if name == "hit" else 24)

    def enemy_attacked(self, enemy):
        self.bf.set(self.damage_flash, 12)
        index = next(index for index, entry in enumerate(self.enemies) if entry[0] == enemy)
        self.actor_effect(index, ATTACKING, 10)

    def enemy_step(self, enemy, direction, positive, negative):
        bf = self.bf
        index = next(index for index, entry in enumerate(self.enemies) if entry[0] == enemy)
        with bf.scratch(2 + self.extra_tile_cell) as base:
            previous = self.position_cell(base, base + 2)
            moved = base + 1
            bf.copy(enemy, previous)
            super().enemy_step(enemy, direction, positive, negative)
            bf.set(moved, 1)
            with bf.same(previous, enemy):
                bf.clear(moved)
            with bf.nonzero(moved):
                with bf.zero(self.actor_fx[index][1]):
                    self.actor_effect(index, MOVING, 10)

    def door_opened(self, position):
        self.bf.copy(position, self.opened_tile)
        self.bf.set(self.opening, 12)

    def empty_glyph(self, position, sprite):
        bf = self.bf
        with bf.nonzero(self.opening):
            with bf.same(position, self.opened_tile):
                bf.set(sprite, ord("1"))
                for remaining in range(1, 6):
                    with bf.equal(self.opening, remaining):
                        bf.set(sprite, ord("2"))

    def visual_enemy_at(self, position, occupant):
        super().visual_enemy_at(position, occupant)
        bf = self.bf
        with bf.nonzero(self.corpse_visible):
            with bf.zero(occupant):
                for index, (enemy, hp, _) in enumerate(self.enemies):
                    phase, timer = self.actor_fx[index]
                    with bf.nonzero(timer):
                        with bf.equal(phase, FALLEN):
                            with bf.zero(hp):
                                with bf.same(enemy, position):
                                    bf.set(occupant, index + 1)

    def actor_glyph(self, index, kind, sprite):
        super().actor_glyph(index, kind, sprite)
        bf = self.bf
        phase, timer = self.actor_fx[index]
        with bf.nonzero(timer):
            for actor in ACTORS:
                with bf.equal(kind, ord(actor)):
                    for state in range(MOVING, FALLEN + 1):
                        with bf.equal(phase, state):
                            bf.set(sprite, ord(actor_variant(actor, state)))

    def seen_actor(self, index, position, occupant):
        with self.bf.nonzero(self.enemies[index][1]):
            super().seen_actor(index, position, occupant)

    def sample_layers(self, position, active, surface, sprite, layer, distance, speed, x_first):
        super().sample_layers(position, active, surface, sprite, layer, distance, speed, x_first)
        with self.bf.zero(active):
            self.bf.copy(x_first, layer[5])

    def walls(self, surface, depth, slot):
        super().walls(surface, depth, slot)
        bf = self.bf
        center = self.view_height // 2
        with bf.equal(surface, ord("#")):
            with bf.scratch() as illuminated:
                bf.copy(self.column_face, illuminated)
                with bf.nonzero(self.flash):
                    bf.set(illuminated, 1)
                with bf.nonzero(illuminated):
                    for band, radius in enumerate(self.heights()[:3]):
                        with bf.equal(depth, band):
                            for row in range(center - radius, center + radius + 1):
                                bf.set(self.column_inks + row, 2 if band < 2 else 0)

    def stamp_weapon(self, mask, glyph, x_shift=0, down=0, *, flash=False):
        bf = self.bf
        count = 4 if self.view_height == 11 else len(mask)
        left = (self.view_width - len(mask[0])) // 2 + x_shift
        top = self.view_height - count + down
        for row in range(count):
            if top + row >= self.view_height:
                break
            for column, mark in enumerate(mask[(2 * row + 1) * len(mask) // (2 * count)]):
                if mark == "#":
                    bf.set(self.pixel(top + row, left + column), ord(glyph))
                    bf.set(self.inks[top + row].base + 4 * (left + column), 8)
        if flash:
            for row, line in enumerate(FLASH):
                y = top - len(FLASH) + row
                if y <= self.view_height // 2:
                    continue
                for column, mark in enumerate(line):
                    if mark == "#":
                        x = self.view_width // 2 - 2 + column
                        bf.set(self.pixel(y, x), ord(glyph))
                        bf.set(self.inks[y].base + 4 * x, 4)

    def draw_view(self):
        bf = self.bf
        bf.clear(self.corpse_visible)
        for phase, timer in self.actor_fx:
            with bf.nonzero(timer):
                with bf.equal(phase, FALLEN):
                    bf.set(self.corpse_visible, 1)
        super().draw_view()
        with bf.scratch() as pose:
            for value in range(8, 16):
                with bf.equal(self.bob, value):
                    bf.set(pose, 1)
            with bf.nonzero(self.flash):
                bf.set(pose, 2)
                for value in range(1, 4):
                    with bf.equal(self.flash, value):
                        bf.set(pose, 3)
            with bf.nonzero(self.reloading):
                bf.set(pose, 4)
                for value in range(1, 12):
                    with bf.equal(self.reloading, value):
                        bf.set(pose, 5)
            with bf.nonzero(self.switching):
                bf.set(pose, 6)
            self.extra_weapon_pose(pose)
            for weapon, (glyph, mask) in enumerate(self.weapon_visuals):
                with bf.equal(self.weapon, weapon):
                    for index, (x, y, flash) in enumerate(self.weapon_poses):
                        with bf.equal(pose, index):
                            self.stamp_weapon(mask, glyph, x, y, flash=flash)
        with bf.nonzero(self.damage_flash):
            for row in range(self.view_height):
                for col in (0, self.view_width - 1):
                    bf.set(self.inks[row].base + 4 * col, 5)

    def extra_weapon_pose(self, pose):
        """Optional pose override emitted by a newer weapon set."""

    def control_note(self):
        # Present the existing realtime status without the long glyph legend.
        RealTimeCampaign.control_note(self)

    def render_help(self):
        self.bf.literal(b"View: W wall D door S sentry C boss X exit\n")

    def control_summary(self):
        self.bf.literal(b"WASD move  QE turn  F fire  R reload  O door\n")
        self.bf.literal(b"1/2 equip  Esc pause  F11 fullscreen  X exit\n")


def generate_immersion(levels, fov, profile):
    game = ImmersionCampaign(levels, fov, profile)
    game.packet_loop()
    return game.bf.source()
