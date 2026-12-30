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
    BallisticDamage {
        target: EntityId,
        amount_hundredths: u32,
    },
    BallisticPlayerDamaged {
        emitter: EntityId,
        amount_hundredths: u32,
        incoming: [i32; 3],
    },
    BallisticRejected(crate::ballistics::SpawnError),
    DoorOpened {
        x: i32,
        y: i32,
    },
    PlayerDamaged {
        attacker: EntityId,
        amount: u8,
    },
    GuardImpact {
        attacker: EntityId,
    },
    CompilerPhaseTwo {
        actor: EntityId,
    },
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
    ballistics: Option<crate::ballistic_session::Session>,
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

    pub fn ballistic_lab(
        movement: crate::movement_config::MovementConfig,
        config: crate::ballistic_config::Config,
        mp5: bool,
    ) -> Result<Self, &'static str> {
        let mut lab = Self::gunplay_with_movement(movement)?;
        lab.combat.enable_precise_health(100);
        lab.ballistics = Some(crate::ballistic_session::Session::new(
            config,
            mp5,
            &lab.map,
            lab.enemies.iter().map(|actor| actor.family),
        ));
        if mp5 {
            lab.select_ballistic_rifle(true);
        }
        Ok(lab)
    }

    pub fn ballistic_compiler_lab(
        movement: crate::movement_config::MovementConfig,
        config: crate::ballistic_config::Config,
        mp5: bool,
    ) -> Result<Self, &'static str> {
        let mut lab = Self::compiler_lab(movement)?;
        lab.combat.enable_precise_health(100);
        lab.ballistics = Some(crate::ballistic_session::Session::new(
            config,
            mp5,
            &lab.map,
            lab.enemies.iter().map(|actor| actor.family),
        ));
        if let Some(session) = &mut lab.ballistics {
            session.reserve_stock = config.compiler_reserves;
            lab.combat.set_experimental_rifle_reserve(0);
            lab.combat
                .fill_experimental_rifle_reserve(&mut session.reserve_stock[0]);
            let reserve = config.compiler_reserves[1].min(u16::from(u8::MAX));
            session.alternate_ammo.1 = reserve as u8;
            session.reserve_stock[1] -= reserve;
        }
        if mp5 {
            lab.select_ballistic_rifle(true);
        }
        Ok(lab)
    }

    pub fn enable_ballistic_armed_stalker(&mut self) {
        if let Some(session) = self.ballistics.as_mut() {
            session.armed = true;
        }
    }

    pub fn ballistic_flights(&self) -> &[crate::ballistics::Flight] {
        self.ballistics
            .as_ref()
            .map_or(&[], |session| session.frames())
    }

    pub fn ballistic_timing(&mut self, enabled: bool) {
        if let Some(session) = self.ballistics.as_mut() {
            session.timing = enabled;
        }
    }

    pub fn take_ballistic_sweep_cost(&mut self) -> Option<std::time::Duration> {
        self.ballistics.as_mut()?.last_sweep.take()
    }

    pub fn ballistic_metrics(&self) -> Option<(u32, u32, u16)> {
        let session = self.ballistics.as_ref()?;
        let rifle = self.combat.ammunition(Weapon::Rifle)?;
        Some((
            session.shots,
            session.hits,
            u16::from(rifle.1) + session.reserve_stock[usize::from(session.mp5)],
        ))
    }

    pub fn ballistic_health(&self, id: EntityId) -> Option<u32> {
        self.ballistics
            .as_ref()?
            .health
            .get(id.0)
            .map(|health| health.0)
    }

    pub fn mp5_reload_ticks(&self) -> Option<u16> {
        let session = self.ballistics.as_ref()?;
        (session.mp5 && self.combat.weapon().weapon == Weapon::Rifle)
            .then_some(session.config.mp5_reload_ticks)
    }

    pub fn ballistic_ads_ticks(&self) -> Option<u16> {
        let session = self.ballistics.as_ref()?;
        session
            .config
            .profile(session.weapon(self.combat.weapon().weapon))
            .map(|profile| profile.ads_ticks)
    }

    pub fn select_ballistic_rifle(&mut self, mp5: bool) -> bool {
        let Some(session) = &mut self.ballistics else {
            return false;
        };
        let alternate = (session.mp5 != mp5).then_some(&mut session.alternate_ammo);
        if self.combat.experimental_rifle_slot(alternate) {
            session.mp5 = mp5;
            true
        } else {
            false
        }
    }

    pub fn ballistic_mp5(&self) -> bool {
        self.ballistics.as_ref().is_some_and(|session| session.mp5)
    }

    pub(crate) fn stalker_study() -> Result<Self, &'static str> {
        Self::new(Map::parse(include_str!(
            "../assets/native/stalker-study.awmap"
        ))?)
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
            ballistics: None,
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
            if self.ballistics.is_none() {
                self.combat.enable_precise_health(config.maximum);
            }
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
        if let Some(session) = &mut self.ballistics {
            for (recovery, health) in session.recovery.iter_mut().zip(&mut session.health) {
                recovery.step(tick, health);
            }
            if input.combat.reload && self.combat.weapon().weapon == Weapon::Rifle {
                self.combat.fill_experimental_rifle_reserve(
                    &mut session.reserve_stock[usize::from(session.mp5)],
                );
            }
        }
        self.precision.tick(
            1,
            tick as u16,
            (before.position.x / 16) as u16,
            (before.position.y / 16) as u16,
        );
        let previous_enemies: [Option<Body>; SLOTS] = std::array::from_fn(|i| {
            self.ballistics.as_ref()?;
            self.enemies.get(i).map(|enemy| enemy.body)
        });
        self.advance_enemies(player_body(before.position));
        let current_weapon = self.combat.weapon().weapon;
        let ratio = self
            .ballistics
            .as_ref()
            .filter(|s| s.mp5 && current_weapon == Weapon::Rifle)
            .map(|s| (s.config.mp5.stride, s.config.estrato.stride));
        let pose =
            self.player
                .step_with_walk_ratio(input.player, current_weapon, ratio, |candidate| {
                    candidate.fits(&|x, y| self.map.tile(x, y).blocks_movement())
                        && self.enemies.iter().enumerate().all(|(index, enemy)| {
                            self.combat.target_health(EntityId(index)) == Some(0)
                                || !spatial::footprint_overlaps(candidate, enemy.body)
                        })
                });
        let now = self.player.snapshot();
        if let Some(session) = &mut self.ballistics {
            if session.ads_weapon != Some(current_weapon) || !now.ads {
                session.ads_held = 0;
                session.ads_weapon = Some(current_weapon);
            }
            if now.ads {
                session.ads_held = session.ads_held.saturating_add(1);
            }
        }
        let location = cell(now.position);
        if location != cell(before.position) {
            self.collect(location, &mut emit);
        }
        if input.interact {
            self.open_door(location, now.yaw, &mut emit);
        }
        let ballistic_impact =
            self.advance_ballistic_flights(previous_enemies, before, now, &mut emit);
        let map = &self.map;
        let live: [bool; SLOTS] = std::array::from_fn(|index| {
            self.combat
                .target_health(EntityId(index))
                .is_some_and(|hp| hp != 0)
        });
        let enemies = &mut self.enemies;
        let precision = &mut self.precision;
        let mut injured = ballistic_impact;
        let mut pending_melee = None;
        let mut surface = None;
        let observe_surfaces = self.observe_surfaces;
        let stats = &mut self.stats;
        let mut fire_rejected = None;
        let mut ballistics = self.ballistics.as_mut();
        let enough_room = ballistics
            .as_ref()
            .is_none_or(|runtime| runtime.available());
        let ballistic_timing = ballistics
            .as_ref()
            .map(|session| (session.config, session.mp5));
        if !enough_room && input.combat.fire {
            emit(WorldEvent::BallisticRejected(
                crate::ballistics::SpawnError::Saturated,
            ));
        }
        self.combat.step_with_timing(
            Input {
                fire: input.combat.fire && pose.fire_allowed && enough_room,
                ..input.combat
            },
            |weapon| {
                let Some((config, mp5)) = ballistic_timing else {
                    return (None, None);
                };
                let role = match weapon {
                    Weapon::Pistol => crate::ballistics::Weapon::Umbral,
                    Weapon::Shotgun => crate::ballistics::Weapon::Sima,
                    Weapon::Knife => crate::ballistics::Weapon::Linde,
                    Weapon::Rifle if mp5 => crate::ballistics::Weapon::Mp5,
                    Weapon::Rifle => crate::ballistics::Weapon::Estrato,
                };
                (
                    config.profile(role).map(|profile| profile.cooldown as u8),
                    (role == crate::ballistics::Weapon::Mp5)
                        .then_some(config.mp5_reload_ticks as u8),
                )
            },
            |weapon| {
                let effective_ads = ballistics.as_ref().map_or(now.ads, |runtime| {
                    runtime.ads_weapon == Some(weapon)
                        && runtime
                            .config
                            .profile(runtime.weapon(weapon))
                            .is_some_and(|profile| runtime.ads_held >= profile.ads_ticks)
                });
                let offsets = if weapon == Weapon::Knife {
                    (0, 0)
                } else {
                    let radius = precision.radius(
                        weapon.slot(),
                        before.height > 0,
                        now.slide != 0,
                        before.body_height == 144,
                        effective_ads,
                    );
                    let (x, y) = precision.fire(weapon.slot(), radius);
                    (x as i16, y as i16)
                };
                if let Some(runtime) = &mut ballistics {
                    if weapon != Weapon::Knife {
                        fire_rejected = runtime
                            .fire(weapon, pose.aim, offsets, fraction, effective_ads)
                            .err();
                        if fire_rejected.is_none() {
                            runtime.shots = runtime.shots.saturating_add(1);
                        }
                        return None;
                    }
                }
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
                if ballistics.is_some() {
                    pending_melee = hit.map(|hit| hit.target);
                    return None;
                }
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
        if let Some(error) = fire_rejected {
            emit(WorldEvent::BallisticRejected(error));
        }
        if let Some(target) = pending_melee {
            let runtime = self.ballistics.as_mut().expect("experimental melee");
            let amount = runtime.health[target.0].apply(u32::from(runtime.config.linde_damage));
            if amount != 0 {
                runtime.recovery[target.0].hurt(tick, runtime.health[target.0]);
                emit(WorldEvent::BallisticDamage {
                    target,
                    amount_hundredths: amount,
                });
                injured = Some(target);
                if runtime.health[target.0].0 == 0 {
                    self.combat.mark_experimental_target_dead(target);
                    self.stats.kills = (self.stats.kills + 1).min(99);
                    emit(WorldEvent::Combat(Event::Killed { target }));
                }
            }
        }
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
                    && self.ballistics.as_ref().map_or_else(
                        || {
                            u16::from(self.combat.target_health(id).unwrap_or(0))
                                <= self.enemy_config.compiler.phase_health
                        },
                        |session| session.health[id.0].0 <= session.config.compiler_health / 2,
                    )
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
        self.apply_ballistic_player_hits(now, &mut emit);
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

    fn advance_ballistic_flights(
        &mut self,
        previous: [Option<Body>; SLOTS],
        player_before: PlayerSnapshot,
        player_now: PlayerSnapshot,
        emit: &mut impl FnMut(WorldEvent),
    ) -> Option<EntityId> {
        let session = self.ballistics.as_mut()?;
        if session.flights.flights().is_empty() {
            return None;
        }
        session.targets.clear();
        for (index, enemy) in self.enemies.iter().enumerate() {
            if let Some(old) = previous[index].filter(|_| session.health[index].0 > 0) {
                session.sweep_target(index, old, enemy.body);
            }
        }
        if session.armed {
            let mut bounds = player_body(player_before.position).volume();
            let base = i64::from(player_before.height);
            bounds[2] = (base, base + i64::from(player_before.body_height));
            session.targets.push(crate::ballistics::Target {
                id: crate::ballistic_session::PLAYER,
                bounds,
                delta: [
                    (player_now.position.x - player_before.position.x) as i16,
                    (player_now.position.y - player_before.position.y) as i16,
                    (i32::from(player_now.height) - i32::from(player_before.height)) as i16,
                ],
            });
        }
        session.obstacles.clear();
        session.obstacles.extend(self.map.obstacles());
        let mut injured = None;
        let tick = self.combat.snapshot().tick + 1;
        let health = &mut session.health;
        let recovery = &mut session.recovery;
        let hits = &mut session.hits;
        let player_hits = &mut session.player_hits;
        let timing = session.timing.then(std::time::Instant::now);
        session.flights.tick(
            &session.targets,
            &session.obstacles,
            |arrival| match arrival.contact {
                crate::ballistics::Contact::Actor(id) => {
                    if id == crate::ballistic_session::PLAYER {
                        player_hits.push(arrival);
                        return;
                    }
                    if arrival.shot.owner != crate::ballistic_session::PLAYER {
                        return; // Allied volumes stop hostile shots.
                    }
                    let target = EntityId(usize::from(id.0));
                    let slot = &mut health[target.0];
                    let amount = slot.apply(arrival.shot.damage);
                    if amount == 0 {
                        return;
                    }
                    recovery[target.0].hurt(tick, *slot);
                    *hits = hits.saturating_add(1);
                    emit(WorldEvent::BallisticDamage {
                        target,
                        amount_hundredths: amount,
                    });
                    injured = Some(target);
                    if slot.0 == 0 {
                        self.combat.mark_experimental_target_dead(target);
                        self.stats.kills = (self.stats.kills + 1).min(99);
                        emit(WorldEvent::Combat(Event::Killed { target }));
                    }
                }
                crate::ballistics::Contact::Surface if self.observe_surfaces => {
                    if let Some(surface) = crate::combat_vfx::contact(
                        &self.map,
                        arrival.segment_start,
                        arrival.segment_end,
                    ) {
                        emit(WorldEvent::SurfaceImpact(surface));
                    }
                }
                _ => (),
            },
        );
        session.last_sweep = timing.map(|start| start.elapsed());
        injured
    }

    fn apply_ballistic_player_hits(
        &mut self,
        player: PlayerSnapshot,
        emit: &mut impl FnMut(WorldEvent),
    ) {
        let Some(session) = &mut self.ballistics else {
            return;
        };
        for arrival in session.player_hits.drain(..) {
            let emitter = EntityId(usize::from(arrival.shot.owner.0));
            let (fx, fy) = crate::native::aim_vector(player.yaw);
            let dx = -f64::from(arrival.incoming[0]);
            let dy = -f64::from(arrival.incoming[1]);
            if player.guard && dx * fx + dy * fy >= (dy * fx - dx * fy).abs() {
                emit(WorldEvent::GuardImpact { attacker: emitter });
            } else {
                let amount = self
                    .combat
                    .apply_whole_hp_damage((arrival.shot.damage / 100) as u8);
                if amount != 0 {
                    emit(WorldEvent::BallisticPlayerDamaged {
                        emitter,
                        amount_hundredths: u32::from(amount) * 100,
                        incoming: arrival.incoming,
                    });
                }
            }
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
            let experimental_boss = enemy.family == Family::Boss && self.ballistics.is_some();
            if enemy.family == Family::Boss && !experimental_boss {
                enemy.attack_pose = enemy.attack_pose.saturating_sub(1);
                continue;
            }
            let obstacle =
                |x, y| self.map.tile(x, y).blocks_movement() || self.map.tile(x, y) == Tile::Exit;
            let (goal, speed) = if let Some(session) =
                self.ballistics.as_ref().filter(|_| experimental_boss)
            {
                enemy.navigator.config.search_ticks = self.enemy_config.search_ticks;
                let can_see = visible(&self.map, enemy.body.center, player.center);
                let goal = enemy.navigator.pursuit(
                    enemy.body.center,
                    player.center,
                    can_see,
                    &|x, y| !obstacle(x, y),
                );
                let stalker_step =
                    self.enemy_config.patrol_step[crate::enemy_config::Config::slot(Family::Stalker)];
                let speed = enemy.navigator.relative_stride(
                    stalker_step,
                    session.config.compiler_stalker_speed_percent,
                );
                let mut goal = goal.unwrap_or(enemy.body.center);
                let separation = player.center;
                let reach = i32::from(self.enemy_config.compiler.attack_range);
                let approach = (reach - 2 * i32::from(speed)).max(0);
                if can_see
                    && (enemy.body.center.x - separation.x).pow(2)
                        + (enemy.body.center.y - separation.y).pow(2)
                        <= approach.pow(2)
                {
                    goal = enemy.body.center;
                }
                (goal, speed)
            } else if enemy.family == Family::Sentry {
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
            let [dx, dy] = if experimental_boss {
                enemy.navigator.pursuit_delta(enemy.body.center, goal, speed)
            } else {
                let dx = bound(goal.x - enemy.body.center.x);
                let budget = if enemy.family == Family::Sentry {
                    speed - dx.abs()
                } else {
                    speed
                };
                [dx, bound(goal.y - enemy.body.center.y).clamp(-budget, budget)]
            };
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
            if speed != 0 && before == enemy.body.center && before != goal {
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
            if let Some(ballistics) = self
                .ballistics
                .as_mut()
                .filter(|s| s.armed && family == Family::Stalker)
            {
                if dx * dx + dy * dy <= 1024 * 1024
                    && visible(&self.map, player.position, actor.body.center)
                {
                    let origin = [
                        actor.body.center.x,
                        actor.body.center.y,
                        i32::from(actor.body.height) * 3 / 4,
                    ];
                    let target = [player.position.x, player.position.y, i32::from(player.eye)];
                    match ballistics.enemy_fire(index, tick, origin, target) {
                        Ok(true) => actor.attack_pose = ATTACK_POSE_TICKS,
                        Ok(false) => (),
                        Err(error) => emit(WorldEvent::BallisticRejected(error)),
                    }
                }
                continue;
            }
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
        if self.ballistics.is_none() && phase_two && turn % u64::from(config.step_turns) == 0 {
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

#[cfg(test)]
mod ballistic_game_tests {
    use super::*;

    #[test]
    fn playable_fire_consumes_one_round_before_real_impact() {
        let mut lab = Lab::ballistic_lab(Default::default(), Default::default(), false).unwrap();
        let player = lab.player();
        lab.enemies[0].body.center = Point {
            x: player.position.x + TILE,
            y: player.position.y,
        };
        lab.enemies[0].patrol = lab.enemies[0].body.center;
        let id = EntityId(0);
        assert_eq!(lab.ballistic_health(id), Some(15_000));
        let input = TickInput {
            combat: Input {
                fire: true,
                ..Input::default()
            },
            ..TickInput::default()
        };
        lab.step(input, |event| {
            assert!(!matches!(event, WorldEvent::BallisticDamage { .. }))
        });
        assert_eq!(lab.combat().weapon().magazine, 5);
        assert_eq!(lab.ballistic_health(id), Some(15_000));
        assert_eq!(lab.ballistic_flights().len(), 1);
        let mut damage = vec![];
        for _ in 0..8 {
            lab.step(TickInput::default(), |event| {
                if let WorldEvent::BallisticDamage {
                    target,
                    amount_hundredths,
                } = event
                {
                    damage.push((target, amount_hundredths));
                }
            });
        }
        assert_eq!(damage, [(id, 1875)]);
        assert_eq!(lab.ballistic_health(id), Some(13_125));
        assert!(lab.ballistic_flights().is_empty());
    }

    #[test]
    fn experimental_rifle_switch_preserves_independent_ammunition() {
        let mut lab = Lab::ballistic_lab(Default::default(), Default::default(), false).unwrap();
        assert!(lab.select_ballistic_rifle(false));
        for _ in 0..16 {
            lab.step(TickInput::default(), |_| {});
        }
        assert_eq!(lab.combat().weapon().weapon, Weapon::Rifle);
        let fire = TickInput {
            combat: Input {
                fire: true,
                ..Default::default()
            },
            ..Default::default()
        };
        lab.step(fire, |_| {});
        assert_eq!(lab.combat().weapon().magazine, 29);
        assert!(lab.select_ballistic_rifle(true));
        for _ in 0..16 {
            lab.step(TickInput::default(), |_| {});
        }
        assert!(lab.ballistic_mp5());
        assert_eq!(lab.combat().weapon().magazine, 30);
        assert!(lab.select_ballistic_rifle(false));
        for _ in 0..16 {
            lab.step(TickInput::default(), |_| {});
        }
        assert_eq!(lab.combat().weapon().magazine, 29);
    }

    #[test]
    fn armed_actor_damage_arrives_after_emission_and_keeps_the_bearing_after_its_death() {
        let mut lab = Lab::ballistic_lab(Default::default(), Default::default(), false).unwrap();
        lab.enable_ballistic_armed_stalker();
        let player = lab.player();
        let target = [player.position.x, player.position.y, i32::from(player.eye)];
        let origin = [target[0] + TILE, target[1], target[2]];
        assert!(lab
            .ballistics
            .as_mut()
            .unwrap()
            .enemy_fire(1, 0, origin, target)
            .unwrap());
        assert_eq!(lab.combat().snapshot().health, 100);
        lab.combat.mark_experimental_target_dead(EntityId(1));
        let mut events = Vec::new();
        for _ in 0..8 {
            lab.step(TickInput::default(), |event| events.push(event));
        }
        let harm: Vec<_> = events
            .into_iter()
            .filter_map(|event| match event {
                WorldEvent::BallisticPlayerDamaged {
                    emitter,
                    amount_hundredths,
                    incoming,
                } => Some((emitter, amount_hundredths, incoming)),
                _ => None,
            })
            .collect();
        assert_eq!(harm, [(EntityId(1), 2000, [-140, 0, 0])]);
        assert_eq!(lab.combat().snapshot().health, 80);
    }

    #[test]
    fn pause_freezes_projectiles_and_directional_guard_nullifies_damage() {
        let mut lab = Lab::ballistic_lab(Default::default(), Default::default(), false).unwrap();
        lab.enable_ballistic_armed_stalker();
        for _ in 0..18 {
            lab.step(
                TickInput {
                    combat: Input {
                        select: Some(Weapon::Knife),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                |_| {},
            );
        }
        let p = lab.player();
        let target = [p.position.x, p.position.y, i32::from(p.eye)];
        let origin = [target[0] + 256, target[1], target[2]];
        assert!(lab
            .ballistics
            .as_mut()
            .unwrap()
            .enemy_fire(1, 18, origin, target)
            .unwrap());
        let start = lab.combat().snapshot().tick;
        let flight = lab.ballistic_flights()[0];
        for _ in 0..4 {
            lab.step(
                TickInput {
                    player: PlayerInput {
                        paused: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                |_| panic!("paused event"),
            );
        }
        assert_eq!(lab.combat().snapshot().tick, start);
        assert_eq!(lab.ballistic_flights(), &[flight]);
        let mut guard = false;
        for _ in 0..8 {
            lab.step(
                TickInput {
                    player: PlayerInput {
                        guard: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                |event| {
                    assert!(!matches!(event, WorldEvent::BallisticPlayerDamaged { .. }));
                    guard |= matches!(
                        event,
                        WorldEvent::GuardImpact {
                            attacker: EntityId(1)
                        }
                    );
                },
            );
        }
        assert!(guard);
        assert_eq!(lab.combat().snapshot().health, 100);
    }

    #[test]
    fn ballistic_victory_uses_confirmed_death_and_exit() {
        let mut lab = Lab::ballistic_lab(Default::default(), Default::default(), false).unwrap();
        let player = lab.player().position;
        let stalker = EntityId(1);
        lab.combat.mark_experimental_target_dead(EntityId(0));
        lab.combat.mark_experimental_target_dead(EntityId(2));
        {
            let state = lab.ballistics.as_mut().unwrap();
            state.health[0].0 = 0;
            state.health[2].0 = 0;
        }
        lab.enemies[stalker.0].body.center = Point {
            x: player.x + 2 * TILE,
            y: player.y,
        };
        lab.enemies[stalker.0].patrol = lab.enemies[stalker.0].body.center;
        assert_eq!(lab.ballistic_health(stalker), Some(7500));
        assert!(lab.select_ballistic_rifle(false));
        let mut effective_hits = 0;
        let mut kills = 0;
        for _ in 0..55 {
            lab.step(
                TickInput {
                    combat: Input {
                        fire: true,
                        ..Default::default()
                    },
                    ..Default::default()
                },
                |event| match event {
                    WorldEvent::BallisticDamage {
                        target,
                        amount_hundredths: 3750,
                    } if target == stalker => {
                        effective_hits += 1;
                    }
                    WorldEvent::Combat(Event::Killed { target }) if target == stalker => kills += 1,
                    _ => (),
                },
            );
        }
        assert_eq!((effective_hits, kills), (2, 1));
        assert_eq!(lab.ballistic_health(stalker), Some(0));
        assert_eq!(lab.outcome(), Outcome::Running);
        // Position the player on the existing exit to exercise the terminal gate.
        lab.player = Player::with_movement(
            Point {
                x: 17 * TILE + TILE / 2,
                y: 7 * TILE + TILE / 2,
            },
            0,
            JumpProfile::Ms550,
            768,
            Default::default(),
        )
        .unwrap();
        let mut victories = 0;
        for _ in 0..3 {
            lab.step(TickInput::default(), |event| {
                victories += u32::from(event == WorldEvent::Victory)
            });
        }
        assert_eq!((lab.outcome(), victories), (Outcome::Victory, 1));
    }

    #[test]
    fn experimental_compiler_moves_with_collision_and_keeps_8000_hp() {
        let config = crate::ballistic_config::Config::default();
        let mut trial = Lab::ballistic_compiler_lab(Default::default(), config, false).unwrap();
        let mut historical = Lab::compiler_lab(Default::default()).unwrap();
        for lab in [&mut trial, &mut historical] {
            let origin = lab.player().position;
            lab.player = Player::with_movement(
                Point {
                    x: origin.x - 3 * TILE,
                    y: origin.y,
                },
                0,
                JumpProfile::Ms550,
                768,
                Default::default(),
            )
            .unwrap();
        }
        let start = trial.enemies[0].body.center;
        let mut previous = start;
        for _ in 0..100 {
            trial.step(TickInput::default(), |_| {});
            historical.step(TickInput::default(), |_| {});
            let now = trial.enemies[0].body.center;
            assert!(
                (now.x - previous.x).abs().max((now.y - previous.y).abs())
                    <= (i32::from(trial.enemy_config.patrol_step[1]) + 1) / 2
            );
            assert!(trial.enemies[0]
                .body
                .fits(&|x, y| trial.map.tile(x, y).blocks_movement()));
            previous = now;
        }
        assert!(previous.x < start.x);
        assert_eq!(historical.enemies[0].body.center, start);
        assert_eq!(trial.ballistic_health(EntityId(0)), Some(800_000));
    }

    #[test]
    fn compiler_covers_exactly_half_the_stalker_distance_in_open_space() {
        let mut lab =
            Lab::ballistic_compiler_lab(Default::default(), Default::default(), false).unwrap();
        let point = |x| Point { x: x * TILE + TILE / 2, y: 8 * TILE + TILE / 2 };
        for stalker_step in [7, 18, 23] {
            lab.enemy_config.patrol_step[1] = stalker_step;
            lab.enemies[0].body.center = point(6);
            lab.enemies[0].navigator = Navigator::default();
            let mut stalker = lab.enemies[0].body;
            for _ in 0..60 {
                lab.advance_enemies(player_body(point(13)));
                stalker.advance(stalker_step, 0, |_, _| false);
            }
            let boss = lab.enemies[0].body.center;
            assert_eq!(boss.y, point(6).y);
            assert_eq!(2 * (boss.x - point(6).x), stalker.center.x - point(6).x);
            assert_eq!(lab.enemies[0].navigator.intent, crate::navigation::Intent::Chase);
        }
    }
}

#[cfg(test)]
mod checkpoint_three_tests {
    use super::*;

    #[test]
    fn compiler_retains_damage_across_phase_pause_and_loss_of_sight() {
        let mut lab =
            Lab::ballistic_compiler_lab(Default::default(), Default::default(), false).unwrap();
        lab.enable_regeneration(crate::regen_health::Config::default());
        assert_eq!(lab.combat().snapshot().health, 100);
        let config = crate::ballistic_config::Config::default();
        let id = EntityId(0);
        let session = lab.ballistics.as_mut().unwrap();
        session.health[0].apply(400_001);
        session.recovery[0].hurt(0, session.health[0]);
        lab.enemies[0].phase_two = true;
        // Opposite side of the court wall, from the legal starting map.
        lab.player = Player::with_movement(
            Point {
                x: 2 * TILE + TILE / 2,
                y: 10 * TILE + TILE / 2,
            },
            0,
            JumpProfile::Ms550,
            768,
            Default::default(),
        )
        .unwrap();
        assert!(!visible(
            &lab.map,
            lab.player().position,
            lab.enemies[0].body.center
        ));
        let paused = TickInput {
            player: PlayerInput {
                paused: true,
                ..Default::default()
            },
            ..Default::default()
        };
        lab.step(paused, |_| panic!("paused event"));
        for _ in 0..500 {
            lab.step(TickInput::default(), |_| {});
        }
        assert_eq!(lab.ballistic_health(id), Some(399_999));
        let reset = Lab::ballistic_compiler_lab(Default::default(), config, false).unwrap();
        assert_eq!(reset.ballistic_health(id), Some(800_000));
        assert!(!reset.enemies[0].phase_two);
    }

    #[test]
    fn compiler_supplies_are_finite_and_bank_specific() {
        let mut lab =
            Lab::ballistic_compiler_lab(Default::default(), Default::default(), false).unwrap();
        assert_eq!(lab.ballistic_metrics(), Some((0, 0, 360)));
        assert_eq!(lab.combat.ammunition(Weapon::Rifle), Some((30, 255)));
        let session = lab.ballistics.as_ref().unwrap();
        assert_eq!(session.reserve_stock, [105, 105]);
        assert_eq!(session.alternate_ammo, (30, 255));
        assert!(lab.select_ballistic_rifle(true));
        let session = lab.ballistics.as_ref().unwrap();
        assert_eq!(session.reserve_stock, [105, 105]);
        assert_eq!(lab.ballistic_metrics(), Some((0, 0, 360)));
    }
}
