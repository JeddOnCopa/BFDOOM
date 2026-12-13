"""Emit the authoritative gameplay core and its read-only BFN descriptor."""

from dataclasses import dataclass

from .beyond import layout
from .perspective import LAB
from .visual import SCENARIOS, VisualCampaign


GAME_FEEL_LAB = layout(
    16, 16, (2, 7), ((4, 7, "A"), (5, 7, "K"), (7, 7, "D"), (13, 7, "X"),
                     (3, 9, "H"), (12, 10, "C")),
    (("E", 10, 7),),
    ((7, 1, 7, 6), (7, 8, 7, 10), (3, 4, 5, 4), (9, 5, 10, 5), (7, 12, 7, 14)),
)


KINETIC_LAB = layout(
    20, 16, (2, 7),
    ((4, 7, "A"), (5, 7, "G"), (6, 7, "C"), (8, 7, "K"), (10, 7, "D"),
     (17, 7, "X"), (3, 11, "H"), (12, 12, "A"), (15, 12, "C")),
    (("E", 8, 4), ("S", 14, 7), ("T", 15, 11)),
    ((10, 2, 10, 6), (10, 8, 10, 13), (4, 3, 6, 3), (13, 9, 17, 9)),
)


class NativeCampaign(VisualCampaign):
    project_aim = False
    jump_impulse = 4

    def allocate_grid(self):
        self.tick_stamp = self.bf.cells(2)
        return super().allocate_grid()

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            bf.add(self.tick_stamp, 1)
            with bf.zero(self.tick_stamp):
                bf.add(self.tick_stamp + 1, 1)
        super().tick()

    def render_packet(self):
        """Render requests have no effect on the native core."""

    def descriptor(self):
        addresses = (
            self.maze.at(0), self.x_word, self.y_word, self.angle, self.camera_height,
            self.pitch, self.z, self.health, self.weapon, self.key, self.blocking,
            self.paused, self.reloading, self.level, self.left, self.magazine, self.reserve,
            self.shell_mag, self.shell_reserve, self.flash, self.swing, self.hint, self.bob,
            self.switching, self.guard_impact, self.tick_stamp,
        )
        actors = tuple(cell for (tile, hp, _), kind, (phase, timer) in
                       zip(self.enemies, self.kinds, self.actor_fx)
                       for cell in (tile.x, tile.y, hp, kind, phase, timer))
        header = b"BFN\x01" + bytes((self.world_width, self.world_height,
                                    len(self.enemies), len(self.levels)))
        return header + b"".join(cell.to_bytes(2, "little") for cell in (*addresses, *actors))


class KineticCampaign(NativeCampaign):
    def motion_delta(self, vector, remainder, divisor=8):
        bf = self.bf
        # Scale the signed heading component before adding the existing
        # remainder so stance changes preserve the same fixed-point units.
        with bf.nonzero(self.crouching):
            with bf.scratch(4) as magnitude:
                negative, half, discarded = range(magnitude + 1, magnitude + 4)
                self.math.signed_byte(vector, magnitude, negative)
                self.math.split(magnitude, 2, half, discarded)
                bf.clear(vector)
                with bf.zero(negative):
                    bf.copy(half, vector)
                with bf.nonzero(negative):
                    with bf.loop(half):
                        bf.add(half, -1)
                        bf.add(vector, -1)
        super().motion_delta(vector, remainder, divisor)


@dataclass(frozen=True)
class CharacterPhysicsProfile:
    ticks: int
    jump_peak: int = 160
    standing_height: int = 256
    crouching_height: int = 144
    standing_eye: int = 192
    crouching_eye: int = 112

    def altitude(self, age):
        # Use the same subunits as the horizontal spatial authority.
        denominator = self.ticks * self.ticks
        height = (4 * self.jump_peak * age * (self.ticks - age) + denominator // 2) // denominator
        # Quantization cannot lower the sampled apex on odd-length jumps.
        if age in (self.ticks // 2, (self.ticks + 1) // 2):
            height = self.jump_peak
        return height



JUMP_PROFILES = {milliseconds: CharacterPhysicsProfile(milliseconds * 60 // 1000)
                 for milliseconds in (450, 550, 650)}


class SpatialKineticCampaign(KineticCampaign):
    ads_weapons = (0, 1)
    sprint_divisor = 43
    sprint_recovery = (9, 17, 9)

    def __init__(self, levels, *, jump_profile=None, ceilings=None):
        self.jump_profile = jump_profile
        self.ceilings = (768,) * len(levels) if ceilings is None else tuple(ceilings)
        if ceilings is not None and jump_profile is None:
            raise ValueError("map ceilings require an experimental jump profile")
        if self.jump_profile:
            profile = self.jump_profile
            if not (3 <= profile.ticks <= 127 and 0 < profile.jump_peak <= 247
                    and 0 < profile.crouching_eye <= profile.crouching_height
                    <= profile.standing_height <= 512
                    and 0 < profile.standing_eye <= profile.standing_height
                    and all(value % 16 == 0 for value in
                            (profile.crouching_eye, profile.crouching_height,
                             profile.standing_eye, profile.standing_height))):
                raise ValueError("invalid character physics profile")
            if len(self.ceilings) != len(levels) or any(
                    not profile.standing_height <= limit <= 768 for limit in self.ceilings):
                raise ValueError("provide one ceiling per map between standing height and 768")
        super().__init__(levels)

    def load_level(self, number):
        if self.jump_profile:
            bf = self.bf
            profile = self.jump_profile
            for cell in (self.jump_age, self.precise_z, self.precise_z + 1,
                         self.precise_velocity, self.precise_velocity + 1):
                bf.clear(cell)
            ceiling = self.ceilings[number - 1]
            bf.set(self.standing_limit, min(profile.jump_peak, ceiling - profile.standing_height))
            bf.set(self.crouch_limit, min(profile.jump_peak, ceiling - profile.crouching_height))
        super().load_level(number)

    def update_height(self):
        profile = self.jump_profile
        if profile is None:
            super().update_height()
            return
        bf = self.bf
        bf.set(self.body_height, profile.standing_height // 16)
        bf.set(self.camera_height, profile.standing_eye // 16)
        bf.copy(self.standing_limit, self.jump_limit)
        with bf.scratch() as low:
            self.math.less(self.standing_limit, self.precise_z, low)
            with bf.nonzero(self.crouching):
                bf.set(low, 1)
            with bf.nonzero(low):
                bf.set(self.body_height, profile.crouching_height // 16)
                bf.set(self.camera_height, profile.crouching_eye // 16)
                bf.copy(self.crouch_limit, self.jump_limit)
        bf.add_from(self.z, self.camera_height)

    def vertical_step(self):
        profile = self.jump_profile
        if profile is None:
            super().vertical_step()
            return
        bf = self.bf
        with bf.nonzero(self.air):
            with bf.scratch(5) as age_before_step:
                previous_z, clipped, rounded, remainder = range(age_before_step + 1, age_before_step + 5)
                bf.add(self.jump_age, 1)
                bf.copy(self.jump_age, age_before_step)
                bf.copy(self.precise_z, previous_z)
                for age in range(1, profile.ticks):
                    with bf.equal(age_before_step, age):
                        bf.set(self.precise_z, profile.altitude(age))
                        self.math.less(self.jump_limit, self.precise_z, clipped)
                        with bf.nonzero(clipped):
                            bf.copy(self.jump_limit, self.precise_z)
                            if age < profile.ticks // 2:
                                bf.set(self.jump_age, profile.ticks - age)
                                bf.set(self.air, 2)
                        if age >= (profile.ticks + 1) // 2:
                            bf.set(self.air, 2)
                with bf.equal(age_before_step, profile.ticks):
                    for cell in (self.air, self.jump_age, self.velocity, self.precise_z):
                        bf.clear(cell)
                self.words.copy_word(self.precise_z, self.precise_velocity)
                self.words.add_byte(self.precise_velocity, previous_z, subtract=True)
                bf.copy(self.precise_z, rounded)
                bf.add(rounded, 8)
                self.math.split(rounded, 16, self.z, remainder)
                with bf.zero(self.air):
                    self.words.word(self.precise_velocity, 0)

    def allocate_grid(self):
        (self.sprint_held, self.sprint_active, self.weapon_recovery, self.slide_ticks,
         self.ads_held, self.ads_active) = (self.bf.cells() for _ in range(6))
        if self.jump_profile:
            self.jump_age = self.bf.cells()
            self.precise_z = self.bf.cells(2)
            self.precise_velocity = self.bf.cells(2)
            self.damage_band = self.bf.cells()
            self.standing_limit, self.crouch_limit, self.jump_limit = (
                self.bf.cells() for _ in range(3)
            )
        return super().allocate_grid()

    def descriptor(self):
        base = super().descriptor()
        if not self.jump_profile:
            return base
        extension = b"".join(cell.to_bytes(2, "little") for cell in
                             (self.precise_z, self.precise_velocity))
        return b"BFN\x03" + base[4:] + extension

    def stance_fields(self):
        return (*super().stance_fields(), self.sprint_held, self.ads_held)

    def update_sprint(self):
        bf = self.bf
        with bf.scratch() as was_sprinting:
            bf.copy(self.sprint_active, was_sprinting)
            bf.clear(self.sprint_active)
            forward, backward = self.held[:2]
            with bf.nonzero(self.sprint_held):
                with bf.nonzero(forward):
                    with bf.zero(backward):
                        with bf.zero(self.crouching):
                            with bf.zero(self.air):
                                with bf.zero(self.blocking):
                                    bf.set(self.sprint_active, 1)
            with bf.nonzero(self.slide_ticks):
                bf.add(self.slide_ticks, -1)
            with bf.nonzero(was_sprinting):
                with bf.nonzero(self.crouching):
                    with bf.zero(self.air):
                        bf.set(self.slide_ticks, 13)
            with bf.nonzero(self.air):
                bf.clear(self.slide_ticks)
            with bf.nonzero(self.slide_ticks):
                bf.clear(self.sprint_active)
                for weapon, duration in enumerate(self.sprint_recovery):
                    with bf.equal(self.weapon, weapon):
                        bf.set(self.weapon_recovery, duration + 2)
            with bf.zero(self.sprint_active):
                with bf.nonzero(self.weapon_recovery):
                    bf.add(self.weapon_recovery, -1)
            with bf.nonzero(self.sprint_active):
                for weapon, duration in enumerate(self.sprint_recovery):
                    with bf.equal(self.weapon, weapon):
                        bf.set(self.weapon_recovery, duration + 1)
            bf.add_from(self.sprint_active, was_sprinting)
            with bf.equal(was_sprinting, 1):
                bf.clear(self.x_error)
                bf.clear(self.y_error)

    def scale_ads_motion(self, vector):
        bf = self.bf
        with bf.scratch(4) as magnitude:
            negative, share, discarded = range(magnitude + 1, magnitude + 4)
            self.math.signed_byte(vector, magnitude, negative)
            self.math.split(magnitude, 3, share, discarded)
            with bf.loop(share):
                bf.add(share, -1)
                bf.add(magnitude, -1)
            bf.clear(vector)
            with bf.zero(negative):
                bf.copy(magnitude, vector)
            with bf.nonzero(negative):
                with bf.loop(magnitude):
                    bf.add(magnitude, -1)
                    bf.add(vector, -1)

    def motion_delta(self, vector, remainder, divisor=8):
        bf = self.bf
        with bf.zero(self.slide_ticks):
            with bf.nonzero(self.ads_active):
                self.scale_ads_motion(vector)
            super().motion_delta(vector, remainder, divisor)
        with bf.nonzero(self.slide_ticks):
            NativeCampaign.motion_delta(self, vector, remainder, divisor)

    def move_heading(self, angle, dx, on_enter, divisor=8):
        bf = self.bf
        with bf.zero(self.slide_ticks):
            with bf.zero(self.sprint_active):
                super().move_heading(angle, dx, on_enter, divisor)
            with bf.nonzero(self.sprint_active):
                super().move_heading(angle, dx, on_enter, self.sprint_divisor)
        with bf.nonzero(self.slide_ticks):
            with bf.scratch(2) as threshold:
                fast = threshold + 1
                bf.set(threshold, 7)
                self.math.less(threshold, self.slide_ticks, fast)
                with bf.nonzero(fast):
                    super().move_heading(angle, dx, on_enter, 36)
                with bf.zero(fast):
                    super().move_heading(angle, dx, on_enter, 54)

    def attack(self):
        bf = self.bf
        with bf.zero(self.weapon_recovery):
            with bf.zero(self.blocking):
                with bf.equal(self.weapon, 2):
                    bf.literal(b"BFS\x01\x07")
                    bf.go(self.target)
                    bf.emit(",")
                    bf.set(self.swing, 12)
                    bf.set(self.cooldown, 18)
                    self.hit_target(2)
                with bf.scratch() as firearm:
                    bf.copy(self.weapon, firearm)
                    bf.add(firearm, -2)
                    with bf.nonzero(firearm):
                        bf.add(firearm, -1)
                        with bf.nonzero(firearm):
                            super().attack()

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            self.update_sprint()
            bf.clear(self.ads_active)
            with bf.nonzero(self.ads_held):
                with bf.zero(self.weapon_recovery):
                    with bf.zero(self.blocking):
                        for weapon in self.ads_weapons:
                            with bf.equal(self.weapon, weapon):
                                bf.set(self.ads_active, 1)
            with bf.scratch() as acknowledgement:
                bf.literal(b"BFS\x01\x04")
                with bf.zero(self.slide_ticks):
                    bf.output(self.sprint_active)
                with bf.nonzero(self.slide_ticks):
                    bf.set(acknowledgement, 2)
                    bf.output(acknowledgement)
                bf.output(self.weapon_recovery)
                bf.output(self.ads_active)
                bf.go(acknowledgement)
                bf.emit(",")
        super().tick()

    def free_position(self, x, y, blocked):
        bf = self.bf
        bf.literal(b"BFS\x01\x06")
        for cell in (x, x + 1, y, y + 1):
            bf.output(cell)
        bf.go(blocked)
        bf.emit(",")

    def deal_adjacent_damage(self, attacker, requested, health, actual):
        bf = self.bf
        index = next(i for i, entry in enumerate(self.enemies) if entry[0] == attacker)
        bf.clear(actual)
        with bf.scratch(2) as side:
            remaining = side + 1
            bf.literal(bytes((66, 70, 83, 1, 5, index + 1)))
            bf.go(side)
            bf.emit(",")
            with bf.nonzero(side):
                bf.copy(requested, remaining)
                with bf.nonzero(self.blocking):
                    with bf.equal(side, 1):
                        bf.clear(remaining)
                        bf.set(self.guard_impact, 8)
                with bf.loop(remaining):
                    bf.add(remaining, -1)
                    with bf.nonzero(health):
                        bf.add(health, -1)
                        bf.add(actual, 1)

    def aim(self):
        # The host services this request at the exact VM input boundary.
        # Brainfuck still consumes ammunition and applies the returned hit.
        bf = self.bf
        bf.clear(self.target)
        for weapon, magazine in ((0, self.magazine), (1, self.shell_mag)):
            with bf.equal(self.weapon, weapon):
                with bf.nonzero(magazine):
                    bf.literal(b"BFS\x01\x03")
                    bf.go(self.target)
                    bf.emit(",")
                    if self.jump_profile and weapon == 1:
                        with bf.scratch() as target:
                            self.math.split(self.target, 16, self.damage_band, target)
                            bf.copy(target, self.target)

    def hit_target(self, damage):
        if self.jump_profile and damage == 3:
            for band in range(3):
                with self.bf.equal(self.damage_band, band):
                    super().hit_target(damage - band)
        else:
            super().hit_target(damage)


class RifleLabCampaign(SpatialKineticCampaign):
    action_slots = 8
    ads_weapons = (0, 1, 3)
    rifle_capacity = 30
    sprint_recovery = (9, 17, 9, 13)

    def allocate_grid(self):
        self.rifle_mag, self.rifle_reserve, self.rifle_serial = (
            self.bf.cells() for _ in range(3)
        )
        return super().allocate_grid()

    def load_level(self, number):
        super().load_level(number)
        self.bf.set(self.rifle_mag, self.rifle_capacity)
        self.bf.set(self.rifle_reserve, 60)
        self.bf.clear(self.rifle_serial)

    def descriptor(self):
        extension = b"".join(cell.to_bytes(2, "little") for cell in
                             (self.rifle_mag, self.rifle_reserve))
        base = super().descriptor()
        version = 3 if self.jump_profile else 2
        return b"BFN" + bytes((version,)) + base[4:] + extension

    def action(self, index, fire):
        if index != 7:
            super().action(index, fire)
            return
        bf = self.bf
        with bf.zero(self.reloading):
            with bf.zero(self.switching):
                self.start_switch(3)

    def finish_switch(self):
        super().finish_switch()
        with self.bf.equal(self.next_weapon, 3):
            self.switch_to(3)

    def attack(self):
        bf = self.bf
        super().attack()
        with bf.equal(self.weapon, 3):
            with bf.zero(self.blocking):
                with bf.zero(self.weapon_recovery):
                    with bf.zero(self.rifle_mag):
                        self.feedback(b"Magazine empty. Press R to reload.\n")
                        bf.set(self.cooldown, 6)
                    with bf.nonzero(self.rifle_mag):
                        bf.literal(b"BFS\x01\x08")
                        bf.output(self.rifle_serial)
                        bf.output(self.ads_active)
                        bf.go(self.target)
                        bf.emit(",")
                        bf.add(self.rifle_serial, 1)
                        bf.add(self.rifle_mag, -1)
                        self.notice("shot")
                        bf.set(self.flash, 4)
                        self.bounded_add(self.shots, 99, 1)
                        self.rifle_hit()
                        bf.set(self.acted, 1)
                        bf.set(self.cooldown, 6)

    def rifle_hit(self):
        self.hit_target(1)

    def start_reload(self):
        bf = self.bf
        super().start_reload()
        with bf.equal(self.weapon, 3):
            with bf.scratch() as room:
                bf.copy(self.rifle_mag, room)
                bf.add(room, -self.rifle_capacity)
                with bf.nonzero(room):
                    with bf.nonzero(self.rifle_reserve):
                        bf.set(self.reloading, 54)
                        self.feedback(b"Reloading.\n")
                    with bf.zero(self.rifle_reserve):
                        self.feedback(b"Reserve empty.\n")

    def reload(self):
        bf = self.bf
        super().reload()
        with bf.equal(self.weapon, 3):
            with bf.scratch(2) as room:
                loaded = room + 1
                bf.set(room, self.rifle_capacity)
                bf.copy(self.rifle_mag, loaded)
                with bf.loop(loaded):
                    bf.add(loaded, -1)
                    bf.add(room, -1)
                with bf.loop(room):
                    bf.add(room, -1)
                    with bf.zero(self.rifle_reserve):
                        bf.clear(room)
                    with bf.nonzero(self.rifle_reserve):
                        bf.add(self.rifle_reserve, -1)
                        bf.add(self.rifle_mag, 1)
                self.notice("reload")


class GunplayLabCampaign(RifleLabCampaign):
    """Exact damage in fortieths with the existing integral BFN health view."""

    def allocate_grid(self):
        self.damage_residue = tuple(self.bf.cells() for _ in self.enemies)
        return super().allocate_grid()

    def load_level(self, number):
        super().load_level(number)
        for cell in self.damage_residue:
            self.bf.clear(cell)

    def rifle_hit(self):
        bf = self.bf
        for index, (residue, (_, hp, _)) in enumerate(
            zip(self.damage_residue, self.enemies), 1,
        ):
            with bf.equal(self.target, index):
                with bf.nonzero(hp):
                    bf.add(residue, 1)
                    with bf.equal(residue, 40):
                        bf.clear(residue)
                        with bf.scratch() as above_one:
                            bf.copy(hp, above_one)
                            bf.add(above_one, -1)
                            with bf.nonzero(above_one):
                                bf.add(hp, -1)
        # The common operation still owns the final hit, kill and phase notices.
        self.hit_target(1)


def generate_native(scenario="lab", *, kinetic=False, spatial_preview=False, jump_ms=None, ceilings=None, gunplay_balance=False):
    if gunplay_balance and (scenario != "kinetic-lab" or jump_ms is None):
        raise ValueError("gunplay balance requires kinetic-lab and --jump-ms")
    if scenario == "kinetic-lab" and not (kinetic and spatial_preview):
        raise ValueError("Kinetic Lab requires the Kinetic spatial preview")
    labs = {"lab": LAB, "game-feel": GAME_FEEL_LAB, "kinetic-lab": KINETIC_LAB}
    levels = (labs[scenario],) if scenario in labs else SCENARIOS[scenario]
    core = NativeCampaign
    if kinetic:
        core = SpatialKineticCampaign if spatial_preview else KineticCampaign
    if scenario == "kinetic-lab":
        core = GunplayLabCampaign if gunplay_balance else RifleLabCampaign
    if jump_ms is not None and (not kinetic or not spatial_preview or jump_ms not in JUMP_PROFILES):
        raise ValueError("jump profiles require the Kinetic spatial preview and 450, 550 or 650 ms")
    if ceilings is not None and jump_ms is None:
        raise ValueError("map ceilings require --jump-ms")
    game = (core(levels, jump_profile=JUMP_PROFILES[jump_ms], ceilings=ceilings)
            if jump_ms is not None else core(levels))
    game.bf.literal(game.descriptor())
    game.packet_loop()
    return game.bf.source()
