"""Emit the fixed-step campaign and its byte protocol as Brainfuck."""

from .angular import SCALE
from .angular_game import AngularCampaign
from .campaign import EXIT


class RealTimeCampaign(AngularCampaign):
    action_slots = 5

    def __init__(self, levels, fov):
        super().__init__(levels, fov, compact_residue=True)
        self.bf.set(self.enemy_clock, 30)

    def allocate_grid(self):
        bf = self.bf
        (self.paused, self.buttons, self.cooldown, self.reloading,
         self.switching, self.next_weapon, self.enemy_clock, self.sensitivity,
         self.message_clock) = (
            bf.cells() for _ in range(9)
        )
        self.held = tuple(bf.cells() for _ in range(6))
        self.edges = tuple(bf.cells() for _ in range(self.action_slots))
        return super().allocate_grid()

    def fields(self, source, count):
        """Emit successive low-bit extraction, consuming the packet byte."""
        bf = self.bf
        with bf.scratch(2) as quotient:
            bit = quotient + 1
            for index in range(count):
                self.math.split(source, 2, quotient, bit)
                bf.copy(quotient, source)
                yield index, bit

    def movement(self):
        bf = self.bf
        w, s, a, d, q, e = self.held
        with bf.nonzero(q):
            self.fine_rotate(-1)
        with bf.nonzero(e):
            self.fine_rotate(1)
        with bf.scratch(10) as forward:
            side, active, angle, scratch = range(forward + 1, forward + 5)
            bf.copy(w, forward)
            bf.copy(d, side)
            with bf.nonzero(s):
                bf.add(forward, -1)
            with bf.nonzero(a):
                bf.add(side, -1)
            for y, x, offset in ((1, 0, 0), (1, 1, 32), (0, 1, 64), (-1, 1, 96),
                                 (-1, 0, 128), (-1, -1, 160), (0, -1, 192), (1, -1, 224)):
                with bf.equal(forward, y % 256):
                    with bf.equal(side, x % 256):
                        bf.copy(self.angle, angle)
                        bf.add(angle, offset)
                        bf.set(active, 1)
            with bf.nonzero(active):
                self.move_heading(angle, scratch, self.collect, divisor=64)

    def aim(self):
        bf = self.bf
        with bf.scratch(4) as correction:
            bf.set(correction, SCALE)
            self.angular_ray(self.angle, correction, correction + 1, correction + 2, correction + 3)

    def start_reload(self):
        bf = self.bf
        for slot, magazine, reserve, capacity, delay in (
            (0, self.magazine, self.reserve, 6, 45),
            (1, self.shell_mag, self.shell_reserve, 2, 60),
        ):
            with bf.equal(self.weapon, slot):
                with bf.scratch() as missing:
                    bf.copy(magazine, missing)
                    bf.add(missing, -capacity)
                    with bf.nonzero(missing):
                        with bf.zero(reserve):
                            self.feedback(b"Reserve empty.\n")
                        with bf.nonzero(reserve):
                            bf.set(self.reloading, delay)
                            self.feedback(b"Reloading.\n")

    def start_switch(self, weapon):
        bf = self.bf
        with bf.equal(self.weapon, 1 - weapon):
            if weapon:
                with bf.nonzero(self.owned):
                    bf.set(self.next_weapon, weapon)
                    bf.set(self.switching, 15)
            else:
                bf.clear(self.next_weapon)
                bf.set(self.switching, 15)

    def tick(self):
        bf = self.bf
        with bf.zero(self.paused):
            bf.clear(self.acted)
            self.movement()
            with bf.nonzero(self.cooldown):
                bf.add(self.cooldown, -1)
            with bf.nonzero(self.message_clock):
                bf.add(self.message_clock, -1)
            with bf.nonzero(self.reloading):
                bf.add(self.reloading, -1)
                with bf.zero(self.reloading):
                    self.reload()
            with bf.nonzero(self.switching):
                bf.add(self.switching, -1)
                with bf.zero(self.switching):
                    self.finish_switch()
            with bf.scratch() as fire:
                bf.copy(self.buttons, fire)
                for index, pending in enumerate(self.edges):
                    with bf.consume_if(pending):
                        self.action(index, fire)
                with bf.nonzero(fire):
                    with bf.zero(self.reloading):
                        with bf.zero(self.switching):
                            with bf.zero(self.cooldown):
                                self.attack()
            bf.add(self.enemy_clock, -1)
            with bf.zero(self.enemy_clock):
                bf.set(self.enemy_clock, 30)
                with bf.scratch(2) as health:
                    damaged = health + 1
                    bf.copy(self.health, health)
                    self.enemy_turn()
                    self.math.less(self.health, health, damaged)
                    with bf.nonzero(damaged):
                        bf.set(self.message_clock, 120)
            with bf.zero(self.health):
                self.finish(False)
            with bf.nonzero(self.running):
                self.advance()

    def finish_switch(self):
        with self.bf.zero(self.next_weapon):
            self.equip(0)
        with self.bf.nonzero(self.next_weapon):
            self.equip(1)

    def action(self, index, fire):
        bf = self.bf
        if index == 0:
            bf.set(fire, 1)
        elif index == 2:
            self.refresh_heading()
            self.open_door()
        else:
            with bf.zero(self.reloading):
                with bf.zero(self.switching):
                    if index == 1:
                        self.start_reload()
                    else:
                        self.start_switch(index - 3)

    def attack(self):
        bf = self.bf
        self.aim()
        self.shoot()
        bf.set(self.cooldown, 12)
        with bf.nonzero(self.weapon):
            bf.set(self.cooldown, 30)

    def advance(self):
        bf = self.bf
        with bf.scratch(2) as terrain:
            level = terrain + 1
            self.maze.read(self.player, terrain)
            with bf.equal(terrain, EXIT):
                with bf.zero(self.left):
                    bf.copy(self.level, level)
            for number in range(1, len(self.levels) + 1):
                with bf.equal(level, number):
                    if number == len(self.levels):
                        self.finish(True)
                    else:
                        self.load_level(number + 1)
                        self.notice("level")

    def control_note(self):
        bf = self.bf
        with bf.nonzero(self.paused):
            bf.literal(b"PAUSED\n")
        with bf.nonzero(self.reloading):
            bf.literal(b"Reloading...\n")
        with bf.nonzero(self.switching):
            bf.literal(b"Switching weapon...\n")
        with bf.scratch() as terrain:
            self.maze.read(self.player, terrain)
            with bf.equal(terrain, EXIT):
                with bf.nonzero(self.left):
                    bf.literal(b"Exit locked: enemies remain.\n")

    def control_summary(self):
        self.bf.literal(b"hold wsadqe | act fro12 | pause | quit\n")

    def notice(self, name):
        super().notice(name)
        self.bf.set(self.message_clock, 120)

    def render_events(self):
        with self.bf.nonzero(self.message_clock):
            super().render_events()

    def packet_loop(self):
        bf = self.bf
        with bf.scratch(2) as payload:
            high = payload + 1
            with bf.loop(self.running):
                self.read_key()
                with bf.zero(self.command):
                    bf.clear(self.running)
                with bf.equal(self.command, 128):
                    bf.go(payload)
                    bf.emit(",")
                    with bf.loop(payload):
                        bf.add(payload, -1)
                        self.tick()
                        with bf.zero(self.running):
                            bf.clear(payload)
                with bf.equal(self.command, 129):
                    bf.go(payload)
                    bf.emit(",")
                    for index, bit in self.fields(payload, 6):
                        bf.copy(bit, self.held[index])
                with bf.equal(self.command, 130):
                    bf.go(payload)
                    bf.emit(",")
                    bf.go(high)
                    bf.emit(",")
                    with bf.zero(self.paused):
                        bf.add_from(payload, self.angle)
                        with bf.nonzero(self.sensitivity):
                            bf.add_from(payload, self.angle)
                with bf.equal(self.command, 131):
                    bf.go(payload)
                    bf.emit(",")
                    for _, bit in self.fields(payload, 1):
                        bf.copy(bit, self.buttons)
                with bf.equal(self.command, 132):
                    bf.go(payload)
                    bf.emit(",")
                    with bf.zero(self.paused):
                        for index, bit in self.fields(payload, self.action_slots):
                            with bf.nonzero(bit):
                                bf.set(self.edges[index], 1)
                with bf.equal(self.command, 133):
                    self.render_packet()
                with bf.equal(self.command, 134):
                    bf.set(payload, 1)
                    with bf.nonzero(self.paused):
                        bf.clear(payload)
                    bf.copy(payload, self.paused)
                    for edge in self.edges:
                        bf.clear(edge)
                with bf.equal(self.command, 135):
                    bf.go(self.color)
                    bf.emit(",")
                with bf.equal(self.command, 136):
                    bf.go(self.sensitivity)
                    bf.emit(",")
                self.extra_packets(payload)

    def extra_packets(self, payload):
        """Optional protocol extension for newer artifacts."""

    def render_packet(self):
        self.render()
        self.bf.literal(b"\x1e")


def generate_realtime(levels, fov):
    game = RealTimeCampaign(levels, fov)
    game.packet_loop()
    return game.bf.source()
