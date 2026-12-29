//! Deterministic combat slice. The caller supplies an already resolved spatial hit.

pub const TICKS_PER_SECOND: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Pistol,
    Shotgun,
    Knife,
    Rifle,
}

impl Weapon {
    // Magazine capacity, reload ticks, cooldown ticks.
    pub fn slot(self) -> usize {
        match self {
            Self::Pistol => 0,
            Self::Shotgun => 1,
            Self::Knife => 2,
            Self::Rifle => 3,
        }
    }

    fn timing(self) -> (u8, u8, u8) {
        match self {
            Self::Pistol => (6, 45, 12),
            Self::Shotgun => (2, 60, 30),
            Self::Knife => (0, 0, 18),
            Self::Rifle => (30, 54, 6),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeBand {
    Near,
    Middle,
    Far,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub target: EntityId,
    pub band: RangeBand,
}

/// World-space eye and orientation. Position is in 1/256-cell units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    pub eye: [i32; 3],
    pub yaw: u8,
    pub pitch: u8,
}

/// Uses the same accepted hit volumes, fixed-point intersection and obstacle
/// precedence as the historical host, with typed bodies in place of a BFN tape.
pub fn resolve_hit(
    weapon: Weapon,
    aim: Aim,
    offsets: (i16, i16),
    bodies: impl IntoIterator<Item = (u8, crate::spatial::Body)>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<Hit> {
    resolve_hit_with_look(weapon, aim, offsets, (0.0, 0.0), bodies, obstacles)
}

pub(crate) fn resolve_hit_with_look(
    weapon: Weapon,
    aim: Aim,
    offsets: (i16, i16),
    fraction: (f64, f64),
    bodies: impl IntoIterator<Item = (u8, crate::spatial::Body)>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<Hit> {
    use crate::spatial_protocol::{native_distance_band, silhouette_volumes};
    let slot = weapon.slot();
    let end = shot_endpoint(weapon, aim, offsets, fraction);
    let volumes = bodies
        .into_iter()
        .flat_map(|(id, body)| silhouette_volumes(body).map(|volume| (id, volume)));
    let (id, distance) = crate::spatial::query_volume_entry(aim.eye, end, volumes, obstacles)?;
    let band = match native_distance_band(slot, distance) {
        0 => RangeBand::Near,
        1 => RangeBand::Middle,
        _ => RangeBand::Far,
    };
    Some(Hit {
        target: EntityId(usize::from(id)),
        band,
    })
}

pub(crate) fn shot_endpoint(
    weapon: Weapon,
    aim: Aim,
    offsets: (i16, i16),
    fraction: (f64, f64),
) -> [i32; 3] {
    use crate::spatial_protocol::{attack_endpoint, native_range};
    let slot = match weapon {
        Weapon::Pistol => 0,
        Weapon::Shotgun => 1,
        Weapon::Knife => 2,
        Weapon::Rifle => 3,
    };
    let end = attack_endpoint(
        aim.eye,
        (aim.yaw, aim.pitch),
        native_range(slot),
        (i32::from(offsets.0), i32::from(offsets.1)),
    );
    if fraction == (0.0, 0.0) {
        end
    } else {
        let range = native_range(slot);
        let ((fx, fy), pitch) = crate::native::precise_look(aim.yaw, aim.pitch, fraction);
        let lateral = f64::from(i32::from(offsets.0) * range / 256);
        [
            aim.eye[0] + (fx * f64::from(range) - fy * lateral).round() as i32,
            aim.eye[1] + (fy * f64::from(range) + fx * lateral).round() as i32,
            aim.eye[2]
                + ((pitch - 8.0) * f64::from(range / 8)).round() as i32
                + i32::from(offsets.1) * range / 512,
        ]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub fire: bool,
    pub reload: bool,
    pub paused: bool,
    pub select: Option<Weapon>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponState {
    pub weapon: Weapon,
    pub magazine: u8,
    pub reserve: u8,
    pub cooldown: u8,
    pub reload_remaining: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub tick: u64,
    pub health: u8,
    pub magazine: u8,
    pub reserve: u8,
    pub reloading: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    ReloadStarted,
    ReloadCompleted { rounds: u8 },
    WeaponChanged { weapon: Weapon },
    DryFire,
    Attack { weapon: Weapon },
    Damage { target: EntityId, amount: u8 },
    Killed { target: EntityId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divergence {
    pub input: Input,
    pub expected: Snapshot,
    pub actual: Snapshot,
}

pub fn compare(input: Input, expected: Snapshot, actual: Snapshot) -> Result<(), Divergence> {
    if actual == expected {
        Ok(())
    } else {
        Err(Divergence {
            input,
            expected,
            actual,
        })
    }
}

#[derive(Clone, Copy)]
struct Target {
    health: u8,
    rifle_residue: u8,
}

pub struct CombatCore<const N: usize> {
    tick: u64,
    health: u8,
    health_unit: u8,
    equipped: Weapon,
    inventory: [Option<(u8, u8)>; 4],
    cooldown: u8,
    reload_remaining: u8,
    switching: Option<(Weapon, u8)>,
    unowned_shells: u8,
    targets: [Target; N],
}

impl<const N: usize> CombatCore<N> {
    pub fn new(
        health: u8,
        weapon: Weapon,
        magazine: u8,
        reserve: u8,
        targets: [u8; N],
    ) -> Result<Self, &'static str> {
        let mut inventory = [None; 4];
        inventory[weapon.slot()] = Some((magazine, reserve));
        Self::with_inventory(health, weapon, inventory, targets)
    }

    /// Inventory is ordered pistol, shotgun, knife, rifle. Absent slots are not owned.
    pub fn with_inventory(
        health: u8,
        equipped: Weapon,
        inventory: [Option<(u8, u8)>; 4],
        targets: [u8; N],
    ) -> Result<Self, &'static str> {
        let weapons = [
            Weapon::Pistol,
            Weapon::Shotgun,
            Weapon::Knife,
            Weapon::Rifle,
        ];
        if inventory[equipped.slot()].is_none()
            || inventory.iter().zip(weapons).any(|(ammo, weapon)| {
                ammo.is_some_and(|(magazine, reserve)| {
                    magazine > weapon.timing().0 || (weapon == Weapon::Knife && reserve != 0)
                })
            })
        {
            return Err("invalid native inventory");
        }
        Ok(Self {
            tick: 0,
            health,
            health_unit: 1,
            equipped,
            inventory,
            cooldown: 0,
            reload_remaining: 0,
            switching: None,
            unowned_shells: 0,
            targets: targets.map(|health| Target {
                health,
                rifle_residue: 0,
            }),
        })
    }

    pub fn switching_ticks(&self) -> u8 {
        self.switching.map_or(0, |(_, ticks)| ticks)
    }

    pub fn weapon(&self) -> WeaponState {
        let (magazine, reserve) =
            self.inventory[self.equipped.slot()].expect("equipped slot is owned");
        WeaponState {
            weapon: self.equipped,
            magazine,
            reserve,
            cooldown: self.cooldown,
            reload_remaining: self.reload_remaining,
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let weapon = self.weapon();
        Snapshot {
            tick: self.tick,
            health: self.health,
            magazine: weapon.magazine,
            reserve: weapon.reserve,
            reloading: weapon.reload_remaining != 0,
        }
    }

    /// Runs player movement before combat, and supplies the historical pre-jump eye to aim.
    pub fn step_player(
        &mut self,
        player: &mut crate::native_player::Player,
        movement: crate::native_player::PlayerInput,
        input: Input,
        clear: impl Fn(crate::spatial::Body) -> bool,
        aim: impl FnOnce(Aim) -> Option<Hit>,
        emit: impl FnMut(Event),
    ) {
        let paused = input.paused || movement.paused || self.health == 0;
        let pose = player.step(
            crate::native_player::PlayerInput { paused, ..movement },
            self.equipped,
            clear,
        );
        self.step(
            Input {
                paused,
                fire: input.fire && pose.fire_allowed,
                ..input
            },
            || aim(pose.aim),
            emit,
        );
    }

    pub(crate) fn grant_shotgun(&mut self) -> bool {
        let slot = &mut self.inventory[Weapon::Shotgun.slot()];
        if slot.is_some() {
            return false;
        }
        *slot = Some((2, std::mem::take(&mut self.unowned_shells)));
        true
    }

    pub(crate) fn add_reserve(&mut self, weapon: Weapon, amount: u8) {
        let reserve = match &mut self.inventory[weapon.slot()] {
            Some((_, reserve)) => reserve,
            None if weapon == Weapon::Shotgun => &mut self.unowned_shells,
            None => return,
        };
        *reserve = reserve.saturating_add(amount).min(99);
    }

    pub(crate) fn enable_precise_health(&mut self, maximum: u8) {
        self.health_unit = maximum / 5;
        self.health = self.health.saturating_mul(self.health_unit);
    }

    pub(crate) fn set_recovered_health(&mut self, hp: u8) {
        if self.health != 0 {
            self.health = self.health.max(hp.min(5 * self.health_unit));
        }
    }

    pub(crate) fn heal(&mut self) -> bool {
        if self.health >= 5 * self.health_unit {
            return false;
        }
        self.health = self
            .health
            .saturating_add(2 * self.health_unit)
            .min(5 * self.health_unit);
        true
    }

    pub(crate) fn apply_damage(&mut self, amount: u8) -> u8 {
        let amount = amount.saturating_mul(self.health_unit).min(self.health);
        self.health -= amount;
        amount
    }

    pub(crate) fn set_experimental_rifle_reserve(&mut self, reserve: u8) {
        if let Some((_, existing)) = self.inventory[Weapon::Rifle.slot()].as_mut() {
            *existing = reserve;
        }
    }

    pub(crate) fn fill_experimental_rifle_reserve(&mut self, stock: &mut u16) {
        if let Some((_, reserve)) = self.inventory[Weapon::Rifle.slot()].as_mut() {
            let amount = (u16::from(u8::MAX - *reserve)).min(*stock);
            *reserve += amount as u8;
            *stock -= amount;
        }
    }

    pub(crate) fn experimental_rifle_slot(&mut self, alternate: Option<&mut (u8, u8)>) -> bool {
        if self.reload_remaining != 0 || self.switching.is_some() {
            return false;
        }
        let Some(ammo) = self.inventory[Weapon::Rifle.slot()].as_mut() else {
            return false;
        };
        if let Some(alternate) = alternate {
            std::mem::swap(ammo, alternate);
        } else if self.equipped == Weapon::Rifle {
            return true;
        }
        self.switching = Some((Weapon::Rifle, 15));
        true
    }

    pub(crate) fn apply_whole_hp_damage(&mut self, damage: u8) -> u8 {
        let actual = damage.min(self.health);
        self.health -= actual;
        actual
    }

    pub fn ammunition(&self, weapon: Weapon) -> Option<(u8, u8)> {
        self.inventory[weapon.slot()]
    }

    pub(crate) fn set_initial_target_health(&mut self, id: EntityId, health: u8) {
        debug_assert_eq!(self.tick, 0);
        self.targets[id.0].health = health;
    }

    pub(crate) fn mark_experimental_target_dead(&mut self, id: EntityId) {
        self.targets[id.0].health = 0;
    }

    pub fn target_health(&self, id: EntityId) -> Option<u8> {
        self.targets.get(id.0).map(|target| target.health)
    }

    pub fn step(
        &mut self,
        input: Input,
        aim: impl FnOnce() -> Option<Hit>,
        emit: impl FnMut(Event),
    ) {
        self.step_with_weapon(input, |_| aim(), emit);
    }

    pub(crate) fn step_with_weapon(
        &mut self,
        input: Input,
        aim: impl FnOnce(Weapon) -> Option<Hit>,
        emit: impl FnMut(Event),
    ) {
        self.step_with_timing(input, |_| (None, None), aim, emit);
    }

    pub(crate) fn step_with_timing(
        &mut self,
        input: Input,
        timing: impl FnOnce(Weapon) -> (Option<u8>, Option<u8>),
        aim: impl FnOnce(Weapon) -> Option<Hit>,
        mut emit: impl FnMut(Event),
    ) {
        if input.paused || self.health == 0 {
            return;
        }
        self.tick += 1;
        self.cooldown = self.cooldown.saturating_sub(1);
        if self.reload_remaining > 0 {
            self.reload_remaining -= 1;
            if self.reload_remaining == 0 {
                let ammo = self.inventory[self.equipped.slot()]
                    .as_mut()
                    .expect("equipped slot is owned");
                let rounds = (self.equipped.timing().0 - ammo.0).min(ammo.1);
                ammo.0 += rounds;
                ammo.1 -= rounds;
                emit(Event::ReloadCompleted { rounds });
            }
        }
        if let Some((next, remaining)) = self.switching {
            if remaining == 1 {
                self.equipped = next;
                self.switching = None;
                emit(Event::WeaponChanged { weapon: next });
            } else {
                self.switching = Some((next, remaining - 1));
            }
        }
        let weapon = self.equipped;
        let (capacity, delay, default_cadence) = weapon.timing();
        let (cadence, reload) = timing(weapon);
        let ammo = self.inventory[weapon.slot()]
            .as_mut()
            .expect("equipped slot is owned");
        if self.reload_remaining == 0 && self.switching.is_none() {
            if input.reload && ammo.0 < capacity && ammo.1 > 0 {
                self.reload_remaining = reload.unwrap_or(delay);
                emit(Event::ReloadStarted);
            } else if let Some(next) = input
                .select
                .filter(|next| *next != weapon && self.inventory[next.slot()].is_some())
            {
                self.switching = Some((next, 15));
            }
        }
        if !input.fire
            || self.reload_remaining != 0
            || self.cooldown != 0
            || self.switching.is_some()
        {
            return;
        }
        self.cooldown = cadence.unwrap_or(default_cadence);
        if weapon != Weapon::Knife {
            let magazine = &mut self.inventory[weapon.slot()]
                .as_mut()
                .expect("equipped slot is owned")
                .0;
            if *magazine == 0 {
                emit(Event::DryFire);
                return;
            }
            *magazine -= 1;
        }
        emit(Event::Attack { weapon });
        let Some(hit) = aim(weapon) else { return };
        let Some(target) = self
            .targets
            .get_mut(hit.target.0)
            .filter(|target| target.health != 0)
        else {
            return;
        };
        let damage = match weapon {
            Weapon::Pistol => 1,
            Weapon::Shotgun => match hit.band {
                RangeBand::Near => 3,
                RangeBand::Middle => 2,
                RangeBand::Far => 1,
            },
            Weapon::Knife => 2,
            Weapon::Rifle => {
                // One whole point plus 1/40 per valid hit on this target.
                target.rifle_residue += 1;
                let carry = target.rifle_residue / 40;
                target.rifle_residue %= 40;
                1 + carry
            }
        };
        let amount = damage.min(target.health);
        target.health -= amount;
        emit(Event::Damage {
            target: hit.target,
            amount,
        });
        if target.health == 0 {
            emit(Event::Killed { target: hit.target });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn substep_camera_direction_is_used_for_the_actual_hit() {
        use crate::spatial::{Body, Point};
        let fraction = (0.5, 0.0);
        let ((x, y), _) = crate::native::precise_look(0, 8, fraction);
        let body = Body {
            center: Point {
                x: 2000,
                y: 128 + (2000.0 * y / x).round() as i32,
            },
            half_width: 6,
            height: 200,
        };
        let aim = Aim {
            eye: [0, 128, 128],
            yaw: 0,
            pitch: 8,
        };
        assert!(resolve_hit(Weapon::Pistol, aim, (0, 0), [(0, body)], []).is_none());
        assert_eq!(
            resolve_hit_with_look(Weapon::Pistol, aim, (0, 0), fraction, [(0, body)], [])
                .unwrap()
                .target,
            EntityId(0)
        );
    }

    #[test]
    fn typed_spatial_shot_respects_range_and_occlusion_without_bfn() {
        use crate::spatial::{Body, Point, TILE};
        let aim = Aim {
            eye: [0, TILE, 128],
            yaw: 0,
            pitch: 8,
        };
        let body = |cells| Body {
            center: Point {
                x: cells * TILE,
                y: TILE,
            },
            half_width: 48,
            height: 200,
        };
        let wall = [(256, 512), (0, 512), (0, 256)];
        let exposed = resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(4))], []);
        assert_eq!(
            exposed,
            Some(Hit {
                target: EntityId(0),
                band: RangeBand::Middle
            })
        );
        assert_eq!(
            resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(4))], [wall]),
            None
        );
        assert_eq!(
            resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(8))], []),
            None
        );
    }

    #[test]
    fn partial_reload_conserves_ammo_and_paused_ticks_do_not_advance() {
        let mut core = CombatCore::new(5, Weapon::Pistol, 3, 2, []).unwrap();
        let mut events = Vec::new();
        let reload = Input {
            reload: true,
            fire: true,
            paused: false,
            select: None,
        };
        core.step(
            reload,
            || panic!("cannot aim during reload"),
            |event| events.push(event),
        );
        assert_eq!(events, [Event::ReloadStarted]);
        core.step(
            Input {
                paused: true,
                ..reload
            },
            || None,
            |_| {},
        );
        for _ in 0..44 {
            core.step(Input::default(), || None, |_| {});
        }
        assert_eq!(core.snapshot().tick, 45);
        assert!(core.snapshot().reloading);
        core.step(Input::default(), || None, |event| events.push(event));
        assert_eq!(events.last(), Some(&Event::ReloadCompleted { rounds: 2 }));
        assert_eq!((core.snapshot().magazine, core.snapshot().reserve), (5, 0));
    }

    #[test]
    fn rifle_carries_exactly_one_extra_point_per_forty_hits_per_target() {
        let mut core = CombatCore::new(5, Weapon::Rifle, 30, 60, [60, 60]).unwrap();
        let mut hits = [0, 0];
        for i in 0..81 {
            let id = EntityId(usize::from(i % 2 != 0));
            if core.snapshot().magazine == 0 {
                core.step(
                    Input {
                        reload: true,
                        ..Input::default()
                    },
                    || None,
                    |_| {},
                );
                for _ in 0..54 {
                    core.step(Input::default(), || None, |_| {});
                }
            }
            core.step(
                Input {
                    fire: true,
                    ..Input::default()
                },
                || {
                    Some(Hit {
                        target: id,
                        band: RangeBand::Near,
                    })
                },
                |event| {
                    if let Event::Damage { target, amount } = event {
                        hits[target.0] += amount;
                    }
                },
            );
            if i == 78 {
                assert_eq!(hits, [41, 39]);
            }
            for _ in 0..5 {
                core.step(Input::default(), || None, |_| {});
            }
        }
        assert_eq!(hits, [42, 41]);
        assert_eq!(core.target_health(EntityId(0)), Some(18));
        let reset = CombatCore::new(5, Weapon::Rifle, 30, 60, [60, 60]).unwrap();
        assert_eq!(reset.targets.map(|target| target.rifle_residue), [0, 0]);
    }
}
