"""Generate the campaign. All state mutations below emit Brainfuck."""

from .engine import GridEngine
from .events import EventLog
from .levels import ENEMY_HEALTH, LEVELS

WALL, DOOR, EXIT = map(ord, "#DX")
MAX_HEALTH = 5
MAX_RESERVE = 99
NOTICE = {
    "reload": b"Reloaded.",
    "ammo": b"Pistol ammunition +6.",
    "shells": b"Shotgun shells +4.",
    "shotgun": b"Shotgun acquired.",
    "health": b"Medkit used. Health recovered.",
    "key": b"Key acquired.",
    "door": b"Door opened.",
    "switch": b"Weapon equipped.",
    "hit": b"Target hit.",
    "kill": b"Enemy defeated.",
    "level": b"Level complete. Entering next level.",
    "shot": b"Shot fired.",
    "miss": b"Shot missed.",
    "phase": b"WARNING: THE COMPILER enters phase 2!",
    "damage": b"Enemy attack!",
}
MESSAGES = {key: number for number, key in enumerate(NOTICE, 1)}


class Campaign(GridEngine):
    enemy_slots = 2

    def __init__(self, levels=LEVELS):
        super().__init__(self.enemy_slots)
        bf = self.bf
        self.levels = levels
        self.level, self.key, self.owned, self.weapon = (bf.cells() for _ in range(4))
        self.shell_mag, self.shell_reserve = bf.cells(), bf.cells()
        self.boss_phase = bf.cells()
        self.health, self.magazine, self.reserve, self.left = (bf.cells() for _ in range(4))
        self.patrol_clock = bf.cells()
        self.events = EventLog(bf)
        self.last_seen = tuple((bf.cells(), self.position_cell(), bf.cells()) for _ in self.enemies)
        self.slow_clock, self.fast_clock = bf.cells(), bf.cells()
        self.color, self.turns, self.shots, self.kills = (bf.cells() for _ in range(4))
        scratch_start = self.allocate_grid()
        self.visible_terrain = self.world_table()
        self.map_enemies = self.world_table()
        self.finish_layout(scratch_start)
        for cell, value in ((self.health, MAX_HEALTH), (self.magazine, 6), (self.reserve, 12)):
            bf.set(cell, value)
        self.load_level(1)

    def load_level(self, number):
        rows, spawn, enemies = self.levels[number - 1]
        bf = self.bf
        for cell, value in ((self.level, number), (self.player, self.tile_index(*spawn)),
                            (self.facing, 1), (self.left, len(enemies)),
                            (self.patrol_clock, 3), (self.slow_clock, 4), (self.fast_clock, 2)):
            bf.set(cell, value)
        for cell in (self.key, self.target, self.boss_phase):
            bf.clear(cell)
        for known, position, visible in self.last_seen:
            bf.clear(known)
            bf.clear(position)
            bf.clear(visible)
        self.visible_terrain.load(ord(char) if char in "#DX" else 0
                                  for row in rows for char in row)
        self.load_terrain(rows)
        for index, ((position, hp, step), kind) in enumerate(zip(self.enemies, self.kinds)):
            if index < len(enemies):
                char, x, y = enemies[index]
                for cell, value in ((position, self.tile_index(x, y)), (hp, ENEMY_HEALTH[char]),
                                    (step, self.world_width if char == "T" else 1), (kind, ord(char))):
                    bf.set(cell, value)
            else:
                for cell in (position, hp, step, kind):
                    bf.clear(cell)

    def tile_index(self, x, y):
        return y * self.world_width + x

    def notice(self, name):
        self.events.append(MESSAGES[name])

    def feedback(self, text):
        self.bf.literal(text)

    def bounded_add(self, cell, maximum, count):
        bf = self.bf
        with bf.scratch() as blocked:
            for _ in range(count):
                with bf.equal(cell, maximum):
                    bf.set(blocked, 1)
                with bf.zero(blocked):
                    bf.add(cell, 1)

    def collect(self, terrain):
        bf = self.bf
        with bf.scratch() as taken:
            for char, reserve, amount, message in (
                ("A", self.reserve, 6, "ammo"), ("C", self.shell_reserve, 4, "shells"),
            ):
                with bf.equal(terrain, ord(char)):
                    self.bounded_add(reserve, MAX_RESERVE, amount)
                    bf.set(taken, 1)
                    self.notice(message)
            with bf.equal(terrain, ord("G")):
                with bf.zero(self.owned):
                    bf.set(self.owned, 1)
                    bf.set(self.shell_mag, 2)
                    bf.set(taken, 1)
                    self.notice("shotgun")
            with bf.equal(terrain, ord("H")):
                with bf.scratch() as wounded:
                    bf.copy(self.health, wounded)
                    bf.add(wounded, -MAX_HEALTH)
                    with bf.nonzero(wounded):
                        self.bounded_add(self.health, MAX_HEALTH, 2)
                        bf.set(taken, 1)
                        self.notice("health")
            with bf.equal(terrain, ord("K")):
                bf.set(self.key, 1)
                bf.set(taken, 1)
                self.notice("key")
            with bf.nonzero(taken):
                self.maze.clear_at(self.player)
                self.visible_terrain.clear_at(self.player)

    def move(self, offset, reverse=False):
        self.move_player(offset, reverse, self.collect)

    def open_door(self):
        bf = self.bf
        with bf.scratch(2 + self.extra_tile_cell) as base:
            position = self.position_cell(base, base + 2)
            terrain = base + 1
            bf.copy(self.player, position)
            bf.add_from(self.forward, position)
            self.maze.read(position, terrain)
            with bf.equal(terrain, DOOR):
                with bf.zero(self.key):
                    self.feedback(b"Door locked. Find its key.\n")
                with bf.nonzero(self.key):
                    self.maze.clear_at(position)
                    self.visible_terrain.clear_at(position)
                    bf.set(self.acted, 1)
                    self.notice("door")
                    self.door_opened(position)

    def door_opened(self, position):
        """Optional presentation notification for a successful interaction."""

    def equip(self, weapon):
        bf = self.bf
        with bf.scratch() as changing:
            bf.copy(self.weapon, changing)
            bf.add(changing, -weapon)
            with bf.nonzero(changing):
                if weapon:
                    with bf.zero(self.owned):
                        self.feedback(b"Shotgun not acquired.\n")
                    with bf.nonzero(self.owned):
                        self.switch_to(weapon)
                else:
                    self.switch_to(weapon)

    def switch_to(self, weapon):
        self.bf.set(self.weapon, weapon)
        self.bf.set(self.acted, 1)
        self.notice("switch")

    def shoot(self):
        bf = self.bf
        for weapon, magazine, damage in ((0, self.magazine, 1), (1, self.shell_mag, 3)):
            with bf.equal(self.weapon, weapon):
                with bf.zero(magazine):
                        self.feedback(b"Magazine empty. Press R to reload.\n")
                with bf.nonzero(magazine):
                    bf.add(magazine, -1)
                    self.notice("shot")
                    with bf.zero(self.target):
                        self.notice("miss")
                    self.bounded_add(self.shots, 99, 1)
                    bf.set(self.acted, 1)
                    self.hit_target(damage)

    def hit_target(self, damage):
        bf = self.bf
        for number, ((_, hp, _), kind) in enumerate(zip(self.enemies, self.kinds), 1):
            with bf.equal(self.target, number):
                for _ in range(damage):
                    with bf.nonzero(hp):
                        bf.add(hp, -1)
                self.notice("hit")
                with bf.zero(hp):
                    bf.add(self.left, -1)
                    self.bounded_add(self.kills, 99, 1)
                    self.notice("kill")
                with bf.equal(kind, ord("Z")):
                    with bf.zero(self.boss_phase):
                        for remaining in range(1, 7):
                            with bf.equal(hp, remaining):
                                bf.set(self.boss_phase, 1)
                                self.notice("phase")

    def reload(self):
        bf = self.bf
        for weapon, magazine, reserve, capacity in (
            (0, self.magazine, self.reserve, 6), (1, self.shell_mag, self.shell_reserve, 2),
        ):
            with bf.equal(self.weapon, weapon):
                with bf.scratch(2) as space:
                    loaded = space + 1
                    bf.set(space, capacity)
                    bf.copy(magazine, loaded)
                    with bf.loop(loaded):
                        bf.add(loaded, -1)
                        bf.add(space, -1)
                    with bf.nonzero(space):
                        with bf.zero(reserve):
                            self.feedback(b"Reserve empty.\n")
                        with bf.nonzero(reserve):
                            bf.set(self.acted, 1)
                            self.notice("reload")
                            with bf.loop(space):
                                bf.add(space, -1)
                                with bf.zero(reserve):
                                    bf.clear(space)
                                with bf.nonzero(reserve):
                                    bf.add(reserve, -1)
                                    bf.add(magazine, 1)

    def enemy_turn(self):
        bf = self.bf
        self.bounded_add(self.turns, 99, 1)
        clocks = ((self.patrol_clock, 3), (self.slow_clock, 4), (self.fast_clock, 2))
        for clock, _ in clocks:
            bf.add(clock, -1)
        for (enemy, hp, step), kind in zip(self.enemies, self.kinds):
            with bf.nonzero(self.health):
                with bf.nonzero(hp):
                    with bf.scratch(3) as nominal:
                        actual, side = nominal + 1, nominal + 2
                        with bf.equal(kind, ord("E")):
                            with bf.zero(self.patrol_clock):
                                self.enemy_step(enemy, step, 1, -1)
                            bf.set(nominal, 1)
                        with bf.equal(kind, ord("S")):
                            self.enemy_step(enemy, step, 1, -1)
                            self.enemy_step(enemy, step, 1, -1)
                            bf.set(nominal, 1)
                        with bf.equal(kind, ord("T")):
                            with bf.zero(self.slow_clock):
                                self.enemy_step(enemy, step, self.world_width, -self.world_width)
                            bf.set(nominal, 2)
                        with bf.equal(kind, ord("Z")):
                            with bf.zero(self.boss_phase):
                                with bf.zero(self.patrol_clock):
                                    bf.set(nominal, 2)
                            with bf.nonzero(self.boss_phase):
                                with bf.zero(self.fast_clock):
                                    self.enemy_step(enemy, step, 1, -1)
                                bf.set(nominal, 2)
                        with bf.nonzero(nominal):
                            self.deal_adjacent_damage(enemy, nominal, self.health, actual)
                            with bf.nonzero(actual):
                                self.enemy_attacked(enemy)
                                self.relative_direction(enemy, side)
                                self.events.append(MESSAGES["damage"], subject=kind,
                                                   amount=actual, direction=side)
        for clock, period in clocks:
            with bf.zero(clock):
                bf.set(clock, period)

    def enemy_attacked(self, enemy):
        """Optional presentation notification for an attack that dealt damage."""

    def spot_enemy(self, index, position):
        known, last, visible = self.last_seen[index]
        self.bf.set(known, 1)
        self.bf.set(visible, 1)
        self.bf.copy(position, last)

    def spot_object(self, position, terrain):
        self.visible_terrain.write(position, terrain)

    def minimap(self):
        bf = self.bf
        with bf.scratch() as glyph:
            for (known, position, visible), (_, hp, _), kind in zip(self.last_seen, self.enemies, self.kinds):
                with bf.nonzero(known):
                    with bf.nonzero(hp):
                        bf.copy(kind, glyph)
                        with bf.zero(visible):
                            bf.add(glyph, 32)
                        self.map_enemies.write(position, glyph)
        self.write_minimap()

    def write_minimap(self):
        bf = self.bf
        with bf.scratch(2) as ink:
            facing = ink + 1
            for index, glyph in enumerate(b"^>v<"):
                with bf.equal(self.facing, index):
                    bf.set(facing, glyph)
            for index in range(self.world_width ** 2):
                bf.copy(self.visible_terrain.base + 4 * index, ink)
                with bf.zero(ink):
                    bf.set(ink, ord("."))
                enemy = self.map_enemies.base + 4 * index
                with bf.nonzero(enemy):
                    bf.copy(enemy, ink)
                    bf.clear(enemy)
                with bf.equal(self.player, index):
                    bf.copy(facing, ink)
                bf.output(ink)
                if index % self.world_width == self.world_width - 1:
                    bf.literal(b"\n")

    def display_event(self, kind, subject, amount, direction):
        bf = self.bf
        for key, text in NOTICE.items():
            with bf.equal(kind, MESSAGES[key]):
                if key == "damage":
                    self.damage_notice(subject, amount, direction)
                else:
                    bf.literal(text + b"\n")
                if key == "reload":
                    for weapon, reserve in ((0, self.reserve), (1, self.shell_reserve)):
                        with bf.equal(self.weapon, weapon):
                            with bf.zero(reserve):
                                bf.literal(b"Reserve empty.\n")

    def damage_notice(self, subject, amount, direction):
        bf = self.bf
        with bf.nonzero(self.color):
            bf.literal(b"\x1b[31m")
        bf.literal(b"Enemy attack!\nDAMAGE FROM ")
        for number, label in enumerate((b"FRONT", b"RIGHT", b"BEHIND", b"LEFT"), 1):
            with bf.equal(direction, number):
                bf.literal(label)
        bf.literal(b"\n")
        for symbol, label in ((b"E", b"SENTRY"), (b"S", b"STALKER"),
                              (b"T", b"TANK"), (b"Z", b"THE COMPILER")):
            with bf.equal(subject, symbol[0]):
                bf.literal(label)
        bf.literal(b" HIT: -")
        self.number(amount)
        bf.literal(b" HP\n")
        with bf.nonzero(self.color):
            bf.literal(b"\x1b[0m")

    def render(self):
        bf = self.bf
        for _, _, visible in self.last_seen:
            bf.clear(visible)
        self.draw_view()
        bf.literal(b"\x0c")
        with bf.nonzero(self.color):
            bf.literal(b"\x1b[36m")
        bf.literal(b"BFDOOM\n")
        for label, value in ((b"HP ", self.health), (b"  LEFT ", self.left), (b"  LEVEL ", self.level)):
            bf.literal(label)
            self.number(value)
        bf.literal(b"  DIR ")
        self.heading(b"NESW")
        for weapon, label, magazine, reserve, art in (
            (0, b"PISTOL", self.magazine, self.reserve, b"  _/==\n"),
            (1, b"SHOTGUN", self.shell_mag, self.shell_reserve, b"  _/====\n"),
        ):
            with bf.equal(self.weapon, weapon):
                bf.literal(b"\n" + label + b"  MAG ")
                self.number(magazine)
                bf.literal(b"  RES ")
                self.number(reserve)
                bf.literal(self.weapon_art(weapon, art))
        self.render_extra_weapon()
        with bf.nonzero(self.key):
            bf.literal(b"Key: held\n")
        for (_, hp, _), kind in zip(self.enemies, self.kinds):
            with bf.equal(kind, ord("Z")):
                bf.literal(b"Z - THE COMPILER [")
                with bf.scratch(2) as remaining:
                    empty = remaining + 1
                    bf.copy(hp, remaining)
                    bf.set(empty, 12)
                    with bf.loop(remaining):
                        bf.add(remaining, -1)
                        bf.add(empty, -1)
                        bf.literal(b"#")
                    with bf.loop(empty):
                        bf.add(empty, -1)
                        bf.literal(b".")
                bf.literal(b"]\n")
        self.write_view(reticle=True)
        with bf.nonzero(self.color):
            bf.literal(b"\x1b[0m")
        self.minimap()
        self.render_events()
        for health in (1, 2):
            with bf.equal(self.health, health):
                bf.literal(b"CRITICAL HEALTH\n")
        for weapon, magazine in ((0, self.magazine), (1, self.shell_mag)):
            with bf.equal(self.weapon, weapon):
                with bf.zero(magazine):
                    bf.literal(b"EMPTY MAGAZINE: press R to reload.\n")
        for number, kind in enumerate(self.kinds, 1):
            with bf.equal(self.target, number):
                bf.literal(b"Aim target: ")
                bf.output(kind)
                bf.literal(b"\n")
        self.control_note()
        self.render_help()
        self.control_summary()

    def render_help(self):
        bf = self.bf
        bf.literal(b"Walk onto pickups to collect them. H is a medkit tile.\n")
        bf.literal(b"Minimap: lowercase enemies are last seen positions.\n")
        bf.literal(b"E sentry S stalker T tank Z boss | A bullets C shells G shotgun H medkit K key D door X exit\n")

    def render_events(self):
        bf = self.bf
        self.events.present(self.display_event)
        bf.literal(b"Recent:")
        for kind, _, _, _, _ in reversed(self.events.entries):
            with bf.nonzero(kind):
                for key, number in MESSAGES.items():
                    with bf.equal(kind, number):
                        bf.literal(b" " + key.encode("ascii"))
        bf.literal(b"\n")

    def control_summary(self):
        self.bf.literal(b"WASD move Q/E turn F fire R reload 1/2 weapon O open V colors . wait X quit\n")

    def control_note(self):
        """Optional build-time controls hook."""

    def weapon_art(self, weapon, original):
        return original

    def render_extra_weapon(self):
        """Optional HUD entry for alternate weapon sets."""

    def additional_actions(self):
        return {}

    def finish(self, victory):
        bf = self.bf
        bf.literal(b"\n=== CAMPAIGN CLEARED ===\n" if victory else b"\n=== YOU FELL ===\n")
        for label, value in ((b"Turns ", self.turns), (b"  Shots ", self.shots), (b"  Kills ", self.kills)):
            bf.literal(label)
            self.number(value)
        bf.literal(b"\nVICTORY\n" if victory else b"\nDEFEAT\n")
        bf.clear(self.running)

    def turn_loop(self):
        bf = self.bf
        with bf.loop(self.running):
            self.render()
            with bf.zero(self.health):
                self.finish(False)
            with bf.nonzero(self.running):
                with bf.scratch(2) as terrain:
                    advance = terrain + 1
                    self.maze.read(self.player, terrain)
                    with bf.equal(terrain, EXIT):
                        with bf.zero(self.left):
                            bf.copy(self.level, advance)
                        with bf.nonzero(self.left):
                            bf.literal(b"Exit locked: enemies remain.\n")
                    with bf.zero(advance):
                        self.read_turn()
                    for number in range(1, len(self.levels) + 1):
                        with bf.equal(advance, number):
                            if number == len(self.levels):
                                self.finish(True)
                            else:
                                self.load_level(number + 1)
                                self.notice("level")

    def read_turn(self):
        bf = self.bf
        bf.clear(self.acted)
        with bf.scratch() as waiting:
            bf.set(waiting, 1)
            with bf.loop(waiting):
                self.read_key()
                for key in (0, ord("x")):
                    with bf.equal(self.command, key):
                        bf.clear(self.running)
                        bf.clear(waiting)
                actions = {
                    "w": lambda: self.move(self.forward), "s": lambda: self.move(self.forward, True),
                    "a": lambda: self.move(self.leftward), "d": lambda: self.move(self.right),
                    "q": lambda: self.rotate(-1), "e": lambda: self.rotate(1), ".": lambda: None,
                }
                actions.update(self.additional_actions())
                for key, action in actions.items():
                    with bf.equal(self.command, ord(key)):
                        action()
                        bf.set(self.acted, 1)
                for key, action in {
                    "f": self.shoot, "r": self.reload, "o": self.open_door,
                    "1": lambda: self.equip(0), "2": lambda: self.equip(1),
                }.items():
                    with bf.equal(self.command, ord(key)):
                        action()
                with bf.equal(self.command, ord("v")):
                    with bf.scratch() as previous:
                        bf.copy(self.color, previous)
                        bf.set(self.color, 1)
                        with bf.nonzero(previous):
                            bf.clear(self.color)
                    bf.clear(waiting)
                with bf.nonzero(self.acted):
                    bf.clear(waiting)
        with bf.nonzero(self.acted):
            self.enemy_turn()


def generate_campaign(levels=LEVELS):
    game = Campaign(levels)
    game.turn_loop()
    return game.bf.source()
