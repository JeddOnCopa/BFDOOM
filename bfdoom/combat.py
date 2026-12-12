"""Combat & Momentum gameplay emitted exclusively as standard Brainfuck."""

from .config import validate_levels
from .expansion import ExpansionCampaign, LEVELS, SLOTS, WIDTH
from .immersion import ATTACKING

MELEE_MASK = ("....###", "...###.", "..###..", ".###...", "###....", "##.....")
CACHES = (((3, 7, "A"), (4, 3, "C")),
          ((3, 9, "A"), (13, 8, "C")),
          ((2, 9, "A"), (3, 7, "C")))


def supply_levels():
    expanded = []
    for (rows, spawn, actors), caches in zip(LEVELS, CACHES):
        grid = [list(row) for row in rows]
        for x, y, glyph in caches:
            assert grid[y][x] == "." and (x, y) != spawn
            grid[y][x] = glyph
        expanded.append((tuple("".join(row) for row in grid), spawn, actors))
    return tuple(expanded)


COMBAT_LEVELS = supply_levels()


class CombatCampaign(ExpansionCampaign):
    action_slots = 7
    jump_impulse = 7
    weapon_visuals = (*ExpansionCampaign.weapon_visuals, ("M", MELEE_MASK))
    weapon_poses = (*ExpansionCampaign.weapon_poses,
                    (-2, -1, False), (2, 1, False), (-2, -1, False), (0, -2, False))

    def allocate_grid(self):
        bf = self.bf
        (self.blocking, self.crouching, self.guard_impact, self.swing, self.z,
         self.velocity, self.air, self.body_height, self.camera_height) = (
            bf.cells() for _ in range(9)
        )
        return super().allocate_grid()

    def load_level(self, number):
        super().load_level(number)
        bf = self.bf
        for cell in (self.guard_impact, self.swing, self.z, self.velocity, self.air):
            bf.clear(cell)
        self.update_height()

    def extra_packets(self, payload):
        bf = self.bf
        with bf.equal(self.command, 137):
            bf.go(payload)
            bf.emit(",")
            stance = self.stance_fields()
            for index, bit in self.fields(payload, len(stance)):
                bf.copy(bit, stance[index])

    def stance_fields(self):
        return self.blocking, self.crouching

    def action(self, index, fire):
        if index == 6:
            bf = self.bf
            with bf.zero(self.air):
                bf.set(self.air, 1)
                bf.set(self.velocity, self.jump_impulse)
        else:
            super().action(index, fire)

    def start_switch(self, weapon):
        bf = self.bf
        with bf.scratch() as changing:
            bf.copy(self.weapon, changing)
            bf.add(changing, -weapon)
            with bf.nonzero(changing):
                if weapon == 1:
                    with bf.nonzero(self.owned):
                        self.queue_weapon(weapon)
                else:
                    self.queue_weapon(weapon)

    def queue_weapon(self, weapon):
        self.bf.set(self.next_weapon, weapon)
        self.bf.set(self.switching, 15)

    def finish_switch(self):
        for weapon in (0, 1, 2):
            with self.bf.equal(self.next_weapon, weapon):
                self.switch_to(weapon)

    def attack(self):
        bf = self.bf
        with bf.zero(self.blocking):
            with bf.equal(self.weapon, 2):
                with bf.scratch(4) as correction:
                    bf.set(correction, 64)
                    self.angular_ray(self.angle, correction, correction + 1,
                                     correction + 2, correction + 3, melee=True)
                bf.set(self.swing, 12)
                bf.set(self.cooldown, 18)
                self.hit_target(2)
            with bf.scratch() as firearm:
                bf.copy(self.weapon, firearm)
                bf.add(firearm, -2)
                with bf.nonzero(firearm):
                    super().attack()

    def deal_adjacent_damage(self, attacker, requested, health, actual):
        bf = self.bf
        with bf.zero(self.blocking):
            super().deal_adjacent_damage(attacker, requested, health, actual)
        with bf.nonzero(self.blocking):
            with bf.scratch(2) as projected:
                side = projected + 1
                bf.copy(health, projected)
                super().deal_adjacent_damage(attacker, requested, projected, actual)
                with bf.nonzero(actual):
                    self.relative_direction(attacker, side)
                    with bf.equal(side, 1):
                        bf.clear(actual)
                        bf.set(self.guard_impact, 8)
                        index = next(i for i, entry in enumerate(self.enemies) if entry[0] == attacker)
                        self.actor_effect(index, ATTACKING, 10)
                    with bf.nonzero(actual):
                        bf.copy(projected, health)

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            for clock in (self.swing, self.guard_impact):
                with bf.nonzero(clock):
                    bf.add(clock, -1)
        super().tick()
        with bf.zero(self.paused):
            self.update_height()
            self.vertical_step()
            self.update_height()

    def vertical_step(self):
        bf = self.bf
        with bf.nonzero(self.air):
            with bf.scratch(5) as speed:
                negative, below, top, ceiling = range(speed + 1, speed + 5)
                self.math.signed_byte(self.velocity, speed, negative)
                with bf.zero(negative):
                    bf.add_from(speed, self.z)
                    bf.copy(self.z, top)
                    bf.add_from(self.body_height, top)
                    bf.set(ceiling, 48)
                    self.math.less(ceiling, top, below)
                    with bf.nonzero(below):
                        bf.copy(ceiling, self.z)
                        bf.copy(self.body_height, top)
                        with bf.loop(top):
                            bf.add(top, -1)
                            bf.add(self.z, -1)
                        bf.clear(self.velocity)
                with bf.nonzero(negative):
                    self.math.less(speed, self.z, below)
                    with bf.zero(below):
                        for cell in (self.z, self.velocity, self.air):
                            bf.clear(cell)
                    with bf.nonzero(below):
                        bf.add_from(self.velocity, self.z)
                with bf.nonzero(self.air):
                    bf.add(self.velocity, -1)
                    with bf.nonzero(negative):
                        bf.set(self.air, 2)

    def update_height(self):
        bf = self.bf
        bf.set(self.body_height, 16)
        bf.set(self.camera_height, 12)
        with bf.nonzero(self.crouching):
            bf.set(self.body_height, 9)
            bf.set(self.camera_height, 7)
        bf.add_from(self.z, self.camera_height)

    def pose_camera(self):
        bf = self.bf
        with bf.scratch(2) as reference:
            shift = reference + 1
            bf.set(reference, 12)
            self.math.less(self.camera_height, reference, shift)
            with bf.nonzero(shift):
                self.shift_column(-1)
            bf.set(reference, 16)
            self.math.less(reference, self.camera_height, shift)
            with bf.nonzero(shift):
                self.shift_column(1)
            bf.set(reference, 28)
            self.math.less(reference, self.camera_height, shift)
            with bf.nonzero(shift):
                self.shift_column(1)

    def shift_column(self, delta):
        indices = range(self.view_height - 1, 0, -1) if delta > 0 else range(self.view_height - 1)
        for row in indices:
            for buffer in (self.column_pixels, self.column_inks):
                self.bf.copy(buffer + row - delta, buffer + row)
        self.background(0 if delta > 0 else self.view_height - 1)

    def extra_weapon_pose(self, pose):
        bf = self.bf
        with bf.nonzero(self.swing):
            bf.set(pose, 7)
            for value in range(1, 7):
                with bf.equal(self.swing, value):
                    bf.set(pose, 8)
        with bf.nonzero(self.blocking):
            bf.set(pose, 9)
            with bf.nonzero(self.guard_impact):
                bf.set(pose, 10)

    def render_extra_weapon(self):
        with self.bf.equal(self.weapon, 2):
            self.bf.literal(b"\nMELEE  MAG --  RES --  MMMM\n")

    def control_note(self):
        super().control_note()
        bf = self.bf
        with bf.nonzero(self.blocking):
            bf.literal(b"Guard\n")
            with bf.nonzero(self.guard_impact):
                bf.literal(b"Impact absorbed\n")
        with bf.nonzero(self.crouching):
            bf.literal(b"Crouch\n")
        with bf.equal(self.air, 1):
            bf.literal(b"Jump\n")
        with bf.equal(self.air, 2):
            bf.literal(b"Fall\n")

    def control_summary(self):
        self.bf.literal(b"WASD move  QE turn  F fire  R reload  O door\n"
                        b"1/2/3 equip  RMB guard  Space jump  LCtrl crouch\n"
                        b"Esc pause  F11 fullscreen  X exit\n")


def generate_combat(levels=COMBAT_LEVELS, fov=60, profile="medium"):
    game = CombatCampaign(validate_levels(levels, width=WIDTH, enemy_slots=SLOTS), fov, profile)
    game.packet_loop()
    return game.bf.source()
