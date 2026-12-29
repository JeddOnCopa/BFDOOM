//! Rust-owned simulation of the converted Gunplay Lab.

use crate::native_core::{CombatCore, EntityId, Event, Input, Weapon};
use crate::native_map::{Family, Map, Tile};
use crate::native_player::{JumpProfile, Player, PlayerInput, PlayerSnapshot};
use crate::spatial::{self, Body, Point, TILE};
use crate::{navigation::Navigator, spatial_protocol::Precision};

const SLOTS: usize = 4;
const ENEMY_PERIOD: u64 = 30;
const ATTACK_POSE_TICKS: u8 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldEvent {
    Combat(Event),
    Collected(Tile),
    DoorLocked,
    SurfaceImpact(crate::combat_vfx::Impact),
    DoorOpened { x: i32, y: i32 },
    PlayerDamaged { attacker: EntityId, amount: u8 },
    GuardImpact { attacker: EntityId },
    CompilerPhaseTwo { actor: EntityId },
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Running,
    Victory,
    Defeat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SessionStats {
    pub turns: u8,
    pub shots: u8,
    pub kills: u8,
}

impl SessionStats {
    pub fn summary(self) -> String {
        format!(
            "Turns {}  Shots {}  Kills {}",
            self.turns, self.shots, self.kills
        )
    }
}

#[derive(Clone, Copy, Default)]
pub struct TickInput {
    pub player: PlayerInput,
    pub combat: Input,
    pub interact: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActorSnapshot {
    pub id: EntityId,
    pub family: Family,
    pub body: Body,
    pub health: u8,
    pub attack_ticks: u8,
    pub visual_intent: u8,
}

/// Read-only inputs for presentation. Terrain is borrowed from its owner.
pub struct LabSnapshot<'a> {
    pub terrain: &'a Map,
    pub player: PlayerSnapshot,
    pub weapon: crate::native_core::WeaponState,
    pub switching: u8,
    pub spread: u8,
    pub combat: crate::native_core::Snapshot,
    pub actors: [Option<ActorSnapshot>; SLOTS],
    pub key: bool,
    pub outcome: Outcome,
}

struct Enemy {
    family: Family,
    body: Body,
    patrol: Point,
    reversed: bool,
    attack_pose: u8,
    navigator: Navigator,
    phase_two: bool,
}

pub struct Lab {
    map: Map,
    player: Player,
    combat: CombatCore<SLOTS>,
    enemies: Vec<Enemy>,
    precision: Precision,
    key: bool,
    outcome: Outcome,
    stats: SessionStats,
    exploration: bool,
    observe_surfaces: bool,
    recovery: Option<crate::regen_health::Recovery>,
    enemy_config: crate::enemy_config::Config,
}

impl Lab {
    pub fn gunplay() -> Result<Self, &'static str> {
        Self::new(Map::parse(include_str!(
            "../assets/native/gunplay-lab.awmap"
        ))?)
    }

    pub fn gunplay_with_movement(
        movement: crate::movement_config::MovementConfig,
    ) -> Result<Self, &'static str> {
        Self::with_movement(
            Map::parse(include_str!("../assets/native/gunplay-lab.awmap"))?,
            movement,
            false,
        )
    }

    pub fn compiler_lab(
        movement: crate::movement_config::MovementConfig,
    ) -> Result<Self, &'static str> {
        Self::with_movement(
            Map::parse(include_str!("../assets/native/compiler-court.awmap"))?,
            movement,
            false,
        )
    }

    pub fn exploration(
        movement: crate::movement_config::MovementConfig,
    ) -> Result<Self, &'static str> {
        Self::with_movement(
            Map::parse(include_str!("../assets/native/gunplay-lab.awmap"))?,
            movement,
            true,
        )
    }

    fn new(map: Map) -> Result<Self, &'static str> {
        Self::with_movement(
            map,
            crate::movement_config::MovementConfig::default(),
            false,
        )
    }

    fn with_movement(
        map: Map,
        movement: crate::movement_config::MovementConfig,
        exploration: bool,
    ) -> Result<Self, &'static str> {
        let mut health = [0; SLOTS];
        let spawns = if exploration {
            &[][..]
        } else {
            map.enemies.as_slice()
        };
        let mut enemies = Vec::with_capacity(spawns.len());
        for (index, spawn) in spawns.iter().enumerate() {
            health[index] = match spawn.family {
                Family::Sentry | Family::Stalker => 2,
                Family::Tank => 5,
                Family::Boss => crate::enemy_config::Compiler::default().health as u8,
            };
            let (w, h) = crate::native::enemy_dimensions(if spawn.family == Family::Boss {
                b'Z'
            } else {
                b'E'
            });
            enemies.push(Enemy {
                family: spawn.family,
                body: Body {
                    center: spawn.position,
                    half_width: (w * 128.0).round() as u8,
                    height: (h * 256.0).round() as u16,
                },
                patrol: spawn.position,
                reversed: false,
                attack_pose: 0,
                navigator: Navigator::default(),
                phase_two: false,
            });
        }
        let shotgun = enemies
            .iter()
            .any(|e| e.family == Family::Boss)
            .then_some((2, 8));
        Ok(Self {
            player: Player::with_movement(map.player, 0, JumpProfile::Ms550, 768, movement)?,
            map,
            combat: CombatCore::with_inventory(
                5,
                Weapon::Pistol,
                [Some((6, 12)), shotgun, Some((0, 0)), Some((30, 60))],
                health,
            )?,
            enemies,
            precision: Precision::default(),
            key: false,
            outcome: Outcome::Running,
            stats: SessionStats::default(),
            exploration,
            observe_surfaces: false,
            recovery: None,
            enemy_config: Default::default(),
        })
    }

    pub fn snapshot(&self) -> LabSnapshot<'_> {
        LabSnapshot {
            terrain: &self.map,
            player: self.player.snapshot(),
            weapon: self.combat.weapon(),
            switching: self.combat.switching_ticks(),
            spread: {
                let pose = self.player.snapshot();
                self.precision.radius(
                    self.combat.weapon().weapon.slot(),
                    pose.height > 0,
                    pose.slide != 0,
                    pose.body_height == 144,
                    pose.ads,
                )
            },
            combat: self.combat.snapshot(),
            actors: std::array::from_fn(|index| {
                let actor = self.enemies.get(index)?;
                let id = EntityId(index);
                Some(ActorSnapshot {
                    id,
                    family: actor.family,
                    body: actor.body,
                    health: self.combat.target_health(id)?,
                    attack_ticks: actor.attack_pose,
                    visual_intent: match actor.navigator.intent {
                        crate::navigation::Intent::Alert => 1,
                        crate::navigation::Intent::Chase => 2,
                        crate::navigation::Intent::Search => 3,
                        _ => 0,
                    },
                })
            }),
            key: self.key,
            outcome: self.outcome,
        }
    }

    #[cfg(feature = "hitmarker-validation")]
    pub fn arrange_hitmarker_validation(&mut self) {
        let player = self.player.snapshot();
        self.combat.grant_shotgun();
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            self.combat
                .set_initial_target_health(EntityId(index), if index == 0 { 25 } else { 0 });
            if index == 0 {
                enemy.body.center = Point {
                    x: player.position.x + 155,
                    y: player.position.y,
                };
                enemy.patrol = enemy.body.center;
            }
        }
    }

    pub fn configure_environment(&mut self, config: crate::environment_config::EnvironmentConfig) {
        let units = config.ceiling_units();
        self.map.ceiling = Some(units);
        self.player.configure_ceiling(units);
    }

    pub fn configure_enemies(&mut self, config: crate::enemy_config::Config) {
        debug_assert_eq!(self.combat.snapshot().tick, 0);
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            if enemy.family == Family::Boss {
                enemy.body.half_width = config.compiler.half_width as u8;
                enemy.body.height = config.compiler.height;
                self.combat
                    .set_initial_target_health(EntityId(index), config.compiler.health as u8);
                continue;
            }
            let slot = crate::enemy_config::Config::slot(enemy.family);
            enemy.body.half_width = config.half_width[slot];
            enemy.body.height = config.height[slot];
            enemy.navigator.config = config;
            self.combat.set_initial_target_health(
                EntityId(index),
                config.health[crate::enemy_config::Config::slot(enemy.family)],
            );
        }
        self.enemy_config = config;
    }

    pub fn enable_regeneration(&mut self, config: crate::regen_health::Config) {
        if config.enabled && self.recovery.is_none() {
            self.combat.enable_precise_health(config.maximum);
            self.recovery = Some(crate::regen_health::Recovery::new(config));
        }
    }

    pub fn health_phase(&self) -> Option<crate::regen_health::Phase> {
        self.recovery.as_ref().map(|state| state.phase)
    }

    pub fn enable_surface_feedback(&mut self) {
        self.observe_surfaces = true;
    }

    pub fn map(&self) -> &Map {
        &self.map
    }
    pub fn player(&self) -> PlayerSnapshot {
        self.player.snapshot()
    }
    pub fn combat(&self) -> &CombatCore<SLOTS> {
        &self.combat
    }
    pub fn has_key(&self) -> bool {
        self.key
    }
    pub fn stats(&self) -> SessionStats {
        self.stats
    }

    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    pub fn actors(&self) -> impl Iterator<Item = (EntityId, Family, Body, u8)> + '_ {
        self.enemies.iter().enumerate().map(|(index, actor)| {
            let id = EntityId(index);
            (
                id,
                actor.family,
                actor.body,
                self.combat.target_health(id).unwrap_or(0),
            )
        })
    }

    pub fn step(&mut self, input: TickInput, emit: impl FnMut(WorldEvent)) {
        self.step_with_look(input, (0.0, 0.0), emit);
    }

    pub(crate) fn step_with_look(
        &mut self,
        input: TickInput,
        fraction: (f64, f64),
        mut emit: impl FnMut(WorldEvent),
    ) {
        if input.player.paused || input.combat.paused || self.outcome != Outcome::Running {
            return;
        }
        let before = self.player.snapshot();
        let tick = self.combat.snapshot().tick + 1;
        self.precision.tick(
            1,
            tick as u16,
            (before.position.x / 16) as u16,
            (before.position.y / 16) as u16,
        );
        self.advance_enemies(player_body(before.position));
        let pose = self
            .player
            .step(input.player, self.combat.weapon().weapon, |candidate| {
                candidate.fits(&|x, y| self.map.tile(x, y).blocks_movement())
                    && self.enemies.iter().enumerate().all(|(index, enemy)| {
                        self.combat.target_health(EntityId(index)) == Some(0)
                            || !spatial::footprint_overlaps(candidate, enemy.body)
                    })
            });
        let now = self.player.snapshot();
        let location = cell(now.position);
        if location != cell(before.position) {
            self.collect(location, &mut emit);
        }
        if input.interact {
            self.open_door(location, now.yaw, &mut emit);
        }
        let map = &self.map;
        let live: [bool; SLOTS] = std::array::from_fn(|index| {
            self.combat
                .target_health(EntityId(index))
                .is_some_and(|hp| hp != 0)
        });
        let enemies = &mut self.enemies;
        let precision = &mut self.precision;
        let mut injured = None;
        let mut surface = None;
        let observe_surfaces = self.observe_surfaces;
        let stats = &mut self.stats;
        self.combat.step_with_weapon(
            Input {
                fire: input.combat.fire && pose.fire_allowed,
                ..input.combat
            },
            |weapon| {
                let offsets = if weapon == Weapon::Knife {
                    (0, 0)
                } else {
                    let radius = precision.radius(
                        weapon.slot(),
                        before.height > 0,
                        now.slide != 0,
                        before.body_height == 144,
                        now.ads,
                    );
                    let (x, y) = precision.fire(weapon.slot(), radius);
                    (x as i16, y as i16)
                };
                let bodies = enemies
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| live[*index])
                    .map(|(index, actor)| (index as u8, actor.body));
                let hit = crate::native_core::resolve_hit_with_look(
                    weapon,
                    pose.aim,
                    offsets,
                    fraction,
                    bodies,
                    map.obstacles(),
                );
                if observe_surfaces && hit.is_none() && weapon != Weapon::Knife {
                    let end =
                        crate::native_core::shot_endpoint(weapon, pose.aim, offsets, fraction);
                    surface = crate::combat_vfx::contact(map, pose.aim.eye, end);
                }
                hit
            },
            |event| {
                if let Event::Damage { target, .. } = event {
                    injured = Some(target);
                }
                match event {
                    Event::Attack { weapon } if weapon != Weapon::Knife => {
                        stats.shots = (stats.shots + 1).min(99)
                    }
                    Event::Killed { .. } => stats.kills = (stats.kills + 1).min(99),
                    _ => {}
                }
                emit(WorldEvent::Combat(event));
            },
        );
        if let Some(impact) = surface {
            emit(WorldEvent::SurfaceImpact(impact));
        }
        if let Some(id) = injured {
            if self.combat.target_health(id).is_some_and(|hp| hp > 0) {
                let actor = &mut self.enemies[id.0];
                actor.attack_pose = 0;
                if actor.family == Family::Sentry {
                    actor.navigator.alert(now.position);
                } else if actor.family == Family::Boss
                    && !actor.phase_two
                    && u16::from(self.combat.target_health(id).unwrap_or(0))
                        <= self.enemy_config.compiler.phase_health
                {
                    actor.phase_two = true;
                    emit(WorldEvent::CompilerPhaseTwo { actor: id });
                }
            }
        }
        for (index, enemy) in self.enemies.iter_mut().enumerate() {
            let hp = self.combat.target_health(EntityId(index)).unwrap_or(0);
            if hp == 0 {
                enemy.navigator.mark_dead();
            }
        }
        let health_before_attack = self.combat.snapshot().health;
        if tick % ENEMY_PERIOD == 0 {
            self.stats.turns = (self.stats.turns + 1).min(99);
        }
        if tick % ENEMY_PERIOD == 0
            || self
                .enemy_config
                .cadence_ticks
                .iter()
                .any(|&period| tick % u64::from(period) == 0)
        {
            self.enemy_turn(now, &mut emit);
        }
        if let Some(recovery) = &mut self.recovery {
            let hp = self.combat.snapshot().health;
            self.combat
                .set_recovered_health(recovery.tick(tick, hp, hp < health_before_attack));
        }
        if !self.exploration && self.combat.snapshot().health == 0 {
            self.outcome = Outcome::Defeat;
            emit(WorldEvent::Defeat);
        } else if !self.exploration
            && self.map.tile(location.0, location.1) == Tile::Exit
            && self.actors().all(|(_, _, _, hp)| hp == 0)
        {
            self.outcome = Outcome::Victory;
            emit(WorldEvent::Victory);
        }
    }

    fn collect(&mut self, (x, y): (i32, i32), emit: &mut impl FnMut(WorldEvent)) {
        let tile = self.map.tile(x, y);
        let taken = match tile {
            Tile::Ammo => {
                self.combat.add_reserve(Weapon::Pistol, 6);
                true
            }
            Tile::Shells => {
                self.combat.add_reserve(Weapon::Shotgun, 4);
                true
            }
            Tile::Shotgun => self.combat.grant_shotgun(),
            Tile::Health => self.combat.heal(),
            Tile::Key => {
                self.key = true;
                true
            }
            _ => false,
        };
        if taken {
            self.map.clear(x, y);
            emit(WorldEvent::Collected(tile));
        }
    }

    fn open_door(&mut self, (x, y): (i32, i32), yaw: u8, emit: &mut impl FnMut(WorldEvent)) {
        let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][usize::from(yaw.wrapping_add(32) / 64)];
        let (x, y) = (x + dx, y + dy);
        if self.map.tile(x, y) != Tile::Door {
            return;
        }
        if self.key {
            self.map.clear(x, y);
            emit(WorldEvent::DoorOpened { x, y });
        } else {
            emit(WorldEvent::DoorLocked);
        }
    }

    fn advance_enemies(&mut self, player: Body) {
        for index in 0..self.enemies.len() {
            let hp = self.combat.target_health(EntityId(index)).unwrap_or(0);
            if hp == 0 {
                continue;
            }
            let (earlier, rest) = self.enemies.split_at_mut(index);
            let (enemy, later) = rest.split_first_mut().expect("enemy slot");
            if enemy.family == Family::Boss {
                enemy.attack_pose = enemy.attack_pose.saturating_sub(1);
                continue;
            }
            let obstacle =
                |x, y| self.map.tile(x, y).blocks_movement() || self.map.tile(x, y) == Tile::Exit;
            let (goal, speed) = if enemy.family == Family::Sentry {
                enemy.navigator.destination(
                    enemy.body.center,
                    player.center,
                    enemy.patrol,
                    hp,
                    enemy.attack_pose != 0,
                    &|x, y| !obstacle(x, y),
                    visible(&self.map, enemy.body.center, player.center),
                )
            } else {
                (
                    enemy.patrol,
                    self.enemy_config.patrol_step[crate::enemy_config::Config::slot(enemy.family)],
                )
            };
            enemy.attack_pose = enemy.attack_pose.saturating_sub(1);
            let bound = |d: i32| d.clamp(-i32::from(speed), i32::from(speed)) as i16;
            let dx = bound(goal.x - enemy.body.center.x);
            let budget = if enemy.family == Family::Sentry {
                speed - dx.abs()
            } else {
                speed
            };
            let dy = bound(goal.y - enemy.body.center.y).clamp(-budget, budget);
            let before = enemy.body.center;
            enemy.body.advance_with(dx, dy, |body| {
                body.fits(&obstacle)
                    && !spatial::footprint_overlaps(body, player)
                    && earlier
                        .iter()
                        .chain(later.iter())
                        .enumerate()
                        .all(|(other, actor)| {
                            let other = if other >= index { other + 1 } else { other };
                            self.combat.target_health(EntityId(other)) == Some(0)
                                || !spatial::footprint_overlaps(body, actor.body)
                        })
            });
            if before == enemy.body.center && before != goal {
                enemy.navigator.blocked();
            }
        }
    }

    fn enemy_turn(&mut self, player: PlayerSnapshot, emit: &mut impl FnMut(WorldEvent)) {
        let tick = self.combat.snapshot().tick;
        let turn = tick / ENEMY_PERIOD;
        for index in 0..self.enemies.len() {
            if self.combat.snapshot().health == 0 {
                break;
            }
            if self.combat.target_health(EntityId(index)) == Some(0) {
                continue;
            }
            let family = self.enemies[index].family;
            if family == Family::Boss {
                if tick % ENEMY_PERIOD == 0 {
                    self.compiler_turn(index, turn, player, emit);
                }
                continue;
            }
            let slot = crate::enemy_config::Config::slot(family);
            let attempts = if tick % ENEMY_PERIOD != 0 {
                0
            } else {
                match family {
                    Family::Sentry => u8::from(turn % 3 == 0),
                    Family::Stalker => 2,
                    Family::Tank => u8::from(turn % 4 == 0),
                    Family::Boss => 0,
                }
            };
            for _ in 0..attempts {
                let actor = &self.enemies[index];
                let delta = if actor.reversed { -TILE } else { TILE };
                let mut target = actor.patrol;
                if family == Family::Tank {
                    target.y += delta;
                } else {
                    target.x += delta;
                }
                let (x, y) = cell(target);
                if self.map.tile(x, y).blocks_movement()
                    || self.map.tile(x, y) == Tile::Exit
                    || cell(player.position) == (x, y)
                    || self.enemies.iter().enumerate().any(|(other, enemy)| {
                        other != index
                            && self.combat.target_health(EntityId(other)) != Some(0)
                            && enemy.patrol == target
                    })
                {
                    self.enemies[index].reversed = !actor.reversed;
                } else {
                    self.enemies[index].patrol = target;
                }
            }
            if tick % u64::from(self.enemy_config.cadence_ticks[slot]) != 0 {
                continue;
            }
            let actor = &mut self.enemies[index];
            let dx = actor.body.center.x - player.position.x;
            let dy = actor.body.center.y - player.position.y;
            if dx * dx + dy * dy > i32::from(self.enemy_config.attack_range[slot]).pow(2)
                || !visible(&self.map, player.position, actor.body.center)
            {
                continue;
            }
            let (fx, fy) = crate::native::aim_vector(player.yaw);
            let front = f64::from(dx) * fx + f64::from(dy) * fy;
            let side = f64::from(dy) * fx - f64::from(dx) * fy;
            if player.guard && front >= 0.0 && front >= side.abs() {
                emit(WorldEvent::GuardImpact {
                    attacker: EntityId(index),
                });
                continue;
            }
            let amount = self
                .combat
                .apply_damage(self.enemy_config.damage[crate::enemy_config::Config::slot(family)]);
            actor.attack_pose = ATTACK_POSE_TICKS;
            emit(WorldEvent::PlayerDamaged {
                attacker: EntityId(index),
                amount,
            });
        }
    }

    fn compiler_turn(
        &mut self,
        index: usize,
        turn: u64,
        player: PlayerSnapshot,
        emit: &mut impl FnMut(WorldEvent),
    ) {
        let config = self.enemy_config.compiler;
        let actor = &self.enemies[index];
        let phase_two = actor.phase_two;
        if phase_two && turn % u64::from(config.step_turns) == 0 {
            let mut target = actor.body;
            target.center.x += if actor.reversed { -TILE } else { TILE };
            let blocked =
                |x, y| self.map.tile(x, y).blocks_movement() || self.map.tile(x, y) == Tile::Exit;
            if target.fits(&blocked)
                && cell(target.center) != cell(player.position)
                && !spatial::footprint_overlaps(target, player_body(player.position))
                && self.enemies.iter().enumerate().all(|(other, foe)| {
                    other == index
                        || self.combat.target_health(EntityId(other)) == Some(0)
                        || !spatial::footprint_overlaps(target, foe.body)
                })
            {
                self.enemies[index].body = target;
            } else {
                self.enemies[index].reversed = !actor.reversed;
            }
        }
        let cadence = if phase_two {
            config.phase2_turns
        } else {
            config.phase1_turns
        };
        if turn % u64::from(cadence) != 0 {
            return;
        }
        let actor = &mut self.enemies[index];
        let x = actor.body.center.x - player.position.x;
        let y = actor.body.center.y - player.position.y;
        if x * x + y * y > i32::from(config.attack_range).pow(2)
            || !visible(&self.map, player.position, actor.body.center)
        {
            return;
        }
        let (dx, dy) = (f64::from(x), f64::from(y));
        let (fx, fy) = crate::native::aim_vector(player.yaw);
        let attacker = EntityId(index);
        actor.attack_pose = ATTACK_POSE_TICKS;
        if player.guard && dx * fx + dy * fy >= (dy * fx - dx * fy).abs() {
            emit(WorldEvent::GuardImpact { attacker });
        } else {
            let amount = self.combat.apply_damage(config.damage as u8);
            emit(WorldEvent::PlayerDamaged { attacker, amount });
        }
    }
}

fn cell(point: Point) -> (i32, i32) {
    (point.x.div_euclid(TILE), point.y.div_euclid(TILE))
}

fn player_body(center: Point) -> Body {
    Body {
        center,
        half_width: 32,
        height: 256,
    }
}

fn visible(map: &Map, from: Point, to: Point) -> bool {
    if from == to {
        return false;
    }
    let units = |value| f64::from(value) / f64::from(TILE);
    crate::native::cast_tiles(
        map.dimensions(),
        |x, y| map.tile(x, y).material(),
        (units(from.x), units(from.y)),
        (units(to.x - from.x), units(to.y - from.y)),
    )
    .is_none_or(|hit| hit.depth >= 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_ceiling_geometry_and_jump_share_the_configured_bound() {
        use crate::{environment_config::EnvironmentConfig, gpu_scene::Environment};
        let mut ceilings = Vec::new();
        let mut jumps = Vec::new();
        for percent in [100, 125, 150, 175, 100] {
            let mut lab =
                Lab::exploration(crate::movement_config::MovementConfig::default()).unwrap();
            let config = EnvironmentConfig(percent);
            lab.configure_environment(config);
            let roof = Environment::from_map(lab.map())
                .vertices
                .iter()
                .map(|v| v[2])
                .fold(0., f32::max);
            let mut peak = 0;
            for tick in 0..50 {
                let mut input = TickInput::default();
                input.player.jump = tick == 0;
                lab.step(input, |_| {});
                let player = lab.player();
                peak = peak.max(player.height);
                assert!(player.height + player.body_height <= config.ceiling_units());
            }
            assert_eq!(roof, f32::from(config.ceiling_units()) / 256.);
            assert_eq!(
                lab.map().surface_height(b'D'),
                crate::native::surface_height(b'D')
            );
            assert_eq!(lab.player().height, 0);
            ceilings.push(roof);
            jumps.push(peak);
        }
        assert_eq!(ceilings[0], ceilings[4]);
        assert_eq!(jumps, [59, 138, 160, 160, 59]);
    }

    #[test]
    fn pause_freezes_reload_and_guard_emits_contact_without_damage() {
        let mut lab = Lab::gunplay().unwrap();
        lab.step(
            TickInput {
                combat: Input {
                    fire: true,
                    ..Input::default()
                },
                ..TickInput::default()
            },
            |_| {},
        );
        lab.step(
            TickInput {
                combat: Input {
                    reload: true,
                    ..Input::default()
                },
                ..TickInput::default()
            },
            |_| {},
        );
        let state = lab.combat().snapshot();
        let weapon = lab.combat().weapon();
        for _ in 0..121 {
            lab.step(
                TickInput {
                    player: PlayerInput {
                        paused: true,
                        ..PlayerInput::default()
                    },
                    ..TickInput::default()
                },
                |_| panic!("pause emitted an event"),
            );
        }
        assert_eq!(state, lab.combat().snapshot());
        assert_eq!(weapon, lab.combat().weapon());
        assert_eq!(lab.stats().shots, 1);

        while lab.combat().snapshot().tick % ENEMY_PERIOD != 0 {
            lab.step(TickInput::default(), |_| {});
        }
        let mut position = lab.player();
        position.guard = true;
        lab.enemies[0].body.center = Point {
            x: position.position.x + TILE / 2,
            y: position.position.y,
        };
        let mut events = Vec::new();
        lab.enemy_turn(position, &mut |event| events.push(event));
        assert!(events.contains(&WorldEvent::GuardImpact {
            attacker: EntityId(0)
        }));
        assert_eq!(lab.combat().snapshot().health, 5);
    }

    #[test]
    fn victory_is_emitted_once_and_keeps_final_counts() {
        let mut lab = Lab::gunplay().unwrap();
        let mut native_ticks = 0;
        for (target, health) in [(0, 2), (1, 2), (2, 5)] {
            for _ in 0..health {
                lab.combat.step_with_weapon(
                    Input {
                        fire: true,
                        ..Input::default()
                    },
                    |_| {
                        Some(crate::native_core::Hit {
                            target: EntityId(target),
                            band: crate::native_core::RangeBand::Near,
                        })
                    },
                    |event| match event {
                        Event::Attack { .. } => lab.stats.shots += 1,
                        Event::Killed { .. } => lab.stats.kills += 1,
                        _ => {}
                    },
                );
                for _ in 0..11 {
                    lab.combat.step(Input::default(), || None, |_| {});
                }
                native_ticks += 12;
                if lab.combat.weapon().magazine == 0 {
                    lab.combat.step(
                        Input {
                            reload: true,
                            ..Input::default()
                        },
                        || None,
                        |_| {},
                    );
                    for _ in 0..45 {
                        lab.combat.step(Input::default(), || None, |_| {});
                    }
                    native_ticks += 46;
                }
            }
        }
        assert_eq!((lab.stats.shots, lab.stats.kills), (9, 3));
        lab.player = Player::new(
            Point {
                x: 17 * TILE + 128,
                y: 7 * TILE + 128,
            },
            0,
            JumpProfile::Ms550,
            768,
        )
        .unwrap();
        let mut events = Vec::new();
        for _ in 0..3 {
            lab.step(TickInput::default(), |event| events.push(event));
        }
        assert_eq!(events, [WorldEvent::Victory]);
        assert_eq!(lab.outcome(), Outcome::Victory);
        assert_eq!(lab.combat.snapshot().tick, native_ticks + 1);
    }

    #[test]
    fn exact_corner_preserves_historical_x_boundary_priority() {
        let lab = Lab::gunplay().unwrap();
        let a = Point {
            x: 3 * TILE + 128,
            y: 3 * TILE + 128,
        };
        let b = Point {
            x: 4 * TILE + 128,
            y: 4 * TILE + 128,
        };
        assert!(!visible(lab.map(), a, b));
        assert!(visible(lab.map(), b, a));
        assert!(!visible(lab.map(), a, a));
    }

    #[test]
    fn exploration_continues_after_normal_defeat_and_across_exit() {
        let mut lab = Lab::exploration(crate::movement_config::MovementConfig::default()).unwrap();
        assert!(lab.actors().next().is_none());
        let health = lab.combat().snapshot().health;
        for _ in 0..900 {
            lab.step(TickInput::default(), |event| {
                assert!(!matches!(
                    event,
                    WorldEvent::PlayerDamaged { .. } | WorldEvent::Victory | WorldEvent::Defeat
                ));
            });
        }
        let position = lab.player().position;
        let mut input = TickInput::default();
        input.player.forward = true;
        input.player.ads = true;
        for _ in 0..20 {
            lab.step(input, |_| {});
        }
        assert_ne!(lab.player().position, position);
        assert!(lab.player().ads);
        assert_eq!(lab.combat().snapshot().health, health);
        let (width, height) = lab.map.dimensions();
        let (x, y) = (0..height as i32)
            .flat_map(|y| (0..width as i32).map(move |x| (x, y)))
            .find(|&(x, y)| lab.map.tile(x, y) == Tile::Exit)
            .unwrap();
        lab.player = Player::new(
            Point {
                x: x * TILE + 128,
                y: y * TILE + 128,
            },
            0,
            JumpProfile::Ms550,
            768,
        )
        .unwrap();
        lab.step(TickInput::default(), |_| {});
        assert_eq!(lab.outcome(), Outcome::Running);
    }

    #[test]
    fn sentry_can_chase_and_defeat_an_idle_player() {
        let mut lab = Lab::gunplay().unwrap();
        let mut damage = 0;
        for _ in 0..1800 {
            lab.step(TickInput::default(), |event| {
                if let WorldEvent::PlayerDamaged {
                    attacker: EntityId(0),
                    amount,
                } = event
                {
                    damage += amount;
                }
            });
            if lab.outcome() == Outcome::Defeat {
                break;
            }
        }
        assert_eq!(damage, 5);
        assert_eq!(lab.outcome(), Outcome::Defeat);
        let tick = lab.combat().snapshot().tick;
        lab.step(TickInput::default(), |_| {
            panic!("terminal state emitted another event")
        });
        assert_eq!(lab.combat().snapshot().tick, tick);
    }

    #[test]
    fn native_lab_interactions_and_shots_are_repeatable() {
        let run = |fps| {
            let mut lab = Lab::gunplay().unwrap();
            let mut log = Vec::new();
            for tick in 0..220 {
                let combat = Input {
                    fire: (2..64).contains(&tick),
                    reload: tick == 100,
                    select: (tick == 135).then_some(Weapon::Shotgun),
                    ..Input::default()
                };
                let state = lab.player();
                let yaw = if tick < 64 {
                    let target = lab.enemies[0].body.center;
                    (f64::from(target.y - state.position.y)
                        .atan2(f64::from(target.x - state.position.x))
                        * 256.0
                        / std::f64::consts::TAU)
                        .round() as i32 as u8
                } else {
                    0
                };
                let player = PlayerInput {
                    yaw_delta: yaw.wrapping_sub(state.yaw) as i8,
                    crouch: tick < 64,
                    forward: (64..205).contains(&tick),
                    sprint: (64..105).contains(&tick),
                    ..PlayerInput::default()
                };
                lab.step(
                    TickInput {
                        player,
                        combat,
                        interact: tick >= 160,
                    },
                    |event| log.push(event),
                );
                for _ in 0..((tick + 1) * fps / 60 - tick * fps / 60) {
                    std::hint::black_box(lab.snapshot());
                }
            }
            assert!(log
                .iter()
                .any(|event| matches!(event, WorldEvent::Combat(Event::Killed { .. }))));
            assert_eq!(usize::from(lab.stats().shots), log.iter().filter(|event|
                matches!(event, WorldEvent::Combat(Event::Attack { weapon }) if *weapon != Weapon::Knife)).count());
            assert_eq!(
                usize::from(lab.stats().kills),
                log.iter()
                    .filter(|event| matches!(event, WorldEvent::Combat(Event::Killed { .. })))
                    .count()
            );
            assert!(log.contains(&WorldEvent::Collected(Tile::Ammo)));
            assert!(log.contains(&WorldEvent::Collected(Tile::Shotgun)));
            assert!(log.contains(&WorldEvent::Collected(Tile::Shells)));
            assert!(log.contains(&WorldEvent::Collected(Tile::Key)));
            assert!(log.contains(&WorldEvent::DoorOpened { x: 10, y: 7 }));
            assert_eq!(lab.map.tile(10, 7), Tile::Floor);
            assert_eq!(lab.combat.ammunition(Weapon::Shotgun), Some((2, 4)));
            (
                lab.player(),
                lab.combat.snapshot(),
                lab.actors()
                    .map(|(id, _, body, hp)| (id, body, hp))
                    .collect::<Vec<_>>(),
                log,
            )
        };
        let baseline = run(30);
        assert_eq!(baseline, run(60));
        assert_eq!(baseline, run(120));
    }

    #[test]
    fn closed_door_requires_adjacent_access_and_retains_the_key() {
        let mut lab = Lab::gunplay().unwrap();
        let mut events = Vec::new();
        lab.open_door((8, 7), 0, &mut |e| events.push(e));
        lab.open_door((9, 7), 0, &mut |e| events.push(e));
        assert_eq!(events, [WorldEvent::DoorLocked]);
        assert!(!visible(
            &lab.map,
            Point {
                x: 9 * TILE + 128,
                y: 7 * TILE + 128
            },
            Point {
                x: 11 * TILE + 128,
                y: 7 * TILE + 128
            }
        ));
        lab.collect((8, 7), &mut |e| events.push(e));
        lab.open_door((9, 7), 31, &mut |e| events.push(e));
        assert!(lab.has_key());
        assert_eq!(lab.map.tile(10, 7), Tile::Floor);
        assert!(visible(
            &lab.map,
            Point {
                x: 9 * TILE + 128,
                y: 7 * TILE + 128
            },
            Point {
                x: 11 * TILE + 128,
                y: 7 * TILE + 128
            }
        ));
        lab.collect((3, 11), &mut |_| {});
        assert_eq!(lab.map.tile(3, 11), Tile::Health);
        lab.combat.apply_damage(3);
        lab.collect((3, 11), &mut |_| {});
        assert_eq!(lab.combat.snapshot().health, 4);
        assert_eq!(lab.map.tile(3, 11), Tile::Floor);
    }
}

#[cfg(test)]
mod compiler_lab_tests {
    use super::*;

    #[test]
    fn compiler_historical_spawn_pause_and_defeat() {
        let mut lab = Lab::compiler_lab(Default::default()).unwrap();
        lab.enable_regeneration(crate::regen_health::Config::default());
        let actor = lab.snapshot().actors[0].unwrap();
        assert_eq!(
            (actor.family, actor.health, cell(actor.body.center)),
            (Family::Boss, 12, (12, 8))
        );
        assert_eq!(lab.snapshot().player.position, Point { x: 2944, y: 2176 });
        for _ in 0..89 {
            lab.step(TickInput::default(), |_| panic!("premature attack"));
        }
        let mut paused = TickInput::default();
        paused.player.paused = true;
        lab.step(paused, |_| panic!("paused event"));
        let mut hits = Vec::new();
        let mut terminal = 0;
        for _ in 0..300 {
            lab.step(TickInput::default(), |event| match event {
                WorldEvent::PlayerDamaged {
                    attacker: EntityId(0),
                    amount,
                } => hits.push(amount),
                WorldEvent::Defeat => terminal += 1,
                _ => {}
            });
        }
        assert_eq!(hits, [40, 40, 20]);
        assert_eq!(terminal, 1);
        assert_eq!(lab.outcome(), Outcome::Defeat);
        assert_eq!(lab.snapshot().combat.tick, 270);
        assert_eq!(
            Lab::compiler_lab(Default::default()).unwrap().outcome(),
            Outcome::Running
        );
    }

    fn victory_trace(fps: u64) -> Vec<(u64, WorldEvent)> {
        let mut lab = Lab::compiler_lab(Default::default()).unwrap();
        let mut seen = Vec::new();
        let mut tick = 0;
        for frame in 1..=fps * 15 {
            while tick < frame * 60 / fps {
                tick += 1;
                let mut input = TickInput::default();
                // Shoot at the spawn with the existing rifle before the first nominal attack.
                if tick == 1 {
                    input.combat.select = Some(Weapon::Rifle);
                }
                input.combat.fire = tick < 100;
                if tick >= 100 {
                    input.player.forward = true;
                }
                lab.step(input, |event| seen.push((tick, event)));
            }
        }
        assert_eq!(lab.outcome(), Outcome::Victory);
        assert_eq!(
            seen.iter()
                .filter(|(_, e)| matches!(e, WorldEvent::CompilerPhaseTwo { .. }))
                .count(),
            1
        );
        assert_eq!(
            seen.iter()
                .filter(|(_, e)| *e == WorldEvent::Victory)
                .count(),
            1
        );
        seen
    }

    #[test]
    fn compiler_victory_is_independent_of_presentation_rate() {
        let expected = victory_trace(60);
        assert_eq!(victory_trace(30), expected);
        assert_eq!(victory_trace(120), expected);
    }

    #[test]
    fn compiler_accepts_confirmed_hits_from_each_weapon() {
        for selection in [
            Weapon::Pistol,
            Weapon::Shotgun,
            Weapon::Knife,
            Weapon::Rifle,
        ] {
            let mut lab = Lab::compiler_lab(Default::default()).unwrap();
            let mut hit = false;
            for tick in 0..65 {
                let mut input = TickInput::default();
                if tick == 0 {
                    input.combat.select = Some(selection);
                }
                input.combat.fire = tick == 32;
                lab.step(input, |event| {
                    hit |= matches!(
                        event,
                        WorldEvent::Combat(Event::Damage {
                            target: EntityId(0),
                            amount: 1..,
                            ..
                        })
                    );
                });
            }
            assert!(hit, "no confirmed impact from {selection:?}");
            assert!(lab.snapshot().actors[0].unwrap().health < 12);
        }
    }

    #[test]
    fn compiler_profile_aba_changes_health_and_damage_on_same_code() {
        let default = include_str!("../../config/enemies.toml").replace("\r\n", "\n");
        let alternate = default.replace(
            "[compiler]\nhealth = 12\ndamage = 2",
            "[compiler]\nhealth = 14\ndamage = 1",
        );
        let trace = |source: &str| {
            let mut lab = Lab::compiler_lab(Default::default()).unwrap();
            lab.configure_enemies(crate::enemy_config::Config::parse(source).unwrap());
            let hp = lab.snapshot().actors[0].unwrap().health;
            let mut damage = 0;
            for _ in 0..90 {
                lab.step(TickInput::default(), |event| {
                    if let WorldEvent::PlayerDamaged { amount, .. } = event {
                        damage += amount;
                    }
                });
            }
            (hp, damage)
        };
        assert_eq!(trace(&default), (12, 2));
        assert_eq!(trace(&alternate), (14, 1));
        assert_eq!(trace(&default), (12, 2));
    }

    #[test]
    fn compiler_moves_horizontally_and_reverses_at_exit() {
        let mut lab = Lab::compiler_lab(Default::default()).unwrap();
        lab.enemies[0].phase_two = true;
        let player = lab.player();
        lab.compiler_turn(0, 2, player, &mut |_| {});
        assert_eq!(cell(lab.enemies[0].body.center), (13, 8));
        lab.compiler_turn(0, 4, player, &mut |_| {});
        assert_eq!(cell(lab.enemies[0].body.center), (13, 8));
        lab.compiler_turn(0, 6, player, &mut |_| {});
        assert_eq!(cell(lab.enemies[0].body.center), (12, 8));
    }
}
