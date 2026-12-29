//! Experimental adapter between the existing Lab and the projectile core.
use crate::{
    ballistic_config::Config,
    ballistics::{ActorId, Flight, Health, Pool, Shot, SpawnError, Target, Volume, Weapon},
    native_core::{self, Aim},
    native_map::{Family, Map},
    spatial::Body,
};

pub(super) const PROJECTILE_CAPACITY: usize = 256;
pub(super) const PLAYER: ActorId = ActorId(u16::MAX);

pub(super) struct Session {
    pub config: Config,
    pub mp5: bool,
    pub alternate_ammo: (u8, u8),
    pub health: [Health; 4],
    pub recovery: [EntityRecovery; 4],
    pub reserve_stock: [u16; 2],
    pub hits: u32,
    pub shots: u32,
    pub timing: bool,
    pub last_sweep: Option<std::time::Duration>,
    pub flights: Pool,
    pub targets: Vec<Target>,
    pub obstacles: Vec<Volume>,
    next_attack: u64,
    pub armed: bool,
    pub ads_held: u16,
    pub ads_weapon: Option<native_core::Weapon>,
    pub player_hits: Vec<crate::ballistics::Arrival>,
    enemy_ammo: [EnemyAmmo; 4],
}

#[derive(Clone, Copy)]
struct EnemyAmmo {
    magazine: u8,
    reserve: u8,
    ready: u64,
}

impl Default for EnemyAmmo {
    fn default() -> Self {
        Self {
            magazine: 6,
            reserve: 12,
            ready: 0,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct EntityRecovery {
    maximum: u32,
    damage: Option<(u64, u32)>,
}

impl EntityRecovery {
    pub fn hurt(&mut self, tick: u64, health: Health) {
        if self.maximum != 0 {
            self.damage = Some((tick, health.0));
        }
    }

    pub fn step(&mut self, tick: u64, health: &mut Health) {
        if let Some((start, initial)) = self.damage.filter(|_| health.0 > 0) {
            let elapsed = tick.saturating_sub(start).saturating_sub(282).min(102);
            health.0 = health
                .0
                .max(initial + (((self.maximum - initial) as u64 * elapsed) / 102) as u32);
            if elapsed == 102 {
                self.damage = None;
            }
        }
    }
}

impl Session {
    pub fn new(
        config: Config,
        mp5: bool,
        map: &Map,
        families: impl Iterator<Item = Family>,
    ) -> Self {
        let mut health = [Health(0); 4];
        let mut recovery = [EntityRecovery::default(); 4];
        for (index, family) in families.enumerate() {
            health[index] = Health(config.health(family));
            let family_slot = match family {
                Family::Sentry => 0,
                Family::Stalker => 1,
                Family::Tank => 2,
                Family::Boss => 3,
            };
            if family_slot != 3
                && config.regeneration[family_slot]
                    == crate::ballistic_config::Regeneration::PlayerTiming
            {
                recovery[index].maximum = health[index].0;
            }
        }
        let (width, height) = map.dimensions();
        Self {
            config,
            mp5,
            alternate_ammo: (30, 60),
            health,
            recovery,
            reserve_stock: [0; 2],
            hits: 0,
            shots: 0,
            timing: false,
            last_sweep: None,
            flights: Pool::new(PROJECTILE_CAPACITY).expect("ballistic capacity"),
            targets: Vec::with_capacity(12),
            obstacles: Vec::with_capacity(width * height),
            next_attack: 0,
            armed: false,
            ads_held: 0,
            ads_weapon: None,
            player_hits: Vec::with_capacity(PROJECTILE_CAPACITY),
            enemy_ammo: [EnemyAmmo::default(); 4],
        }
    }

    pub fn weapon(&self, weapon: native_core::Weapon) -> Weapon {
        match weapon {
            native_core::Weapon::Pistol => Weapon::Umbral,
            native_core::Weapon::Shotgun => Weapon::Sima,
            native_core::Weapon::Knife => Weapon::Linde,
            native_core::Weapon::Rifle if self.mp5 => Weapon::Mp5,
            native_core::Weapon::Rifle => Weapon::Estrato,
        }
    }

    pub fn available(&self) -> bool {
        self.flights.flights().len() + usize::from(self.config.sima_pellets) <= PROJECTILE_CAPACITY
    }

    pub fn frames(&self) -> &[Flight] {
        self.flights.flights()
    }

    pub fn sweep_target(&mut self, id: usize, previous: Body, current: Body) {
        let delta = [
            (current.center.x - previous.center.x) as i16,
            (current.center.y - previous.center.y) as i16,
            0,
        ];
        self.targets.extend(
            crate::spatial_protocol::silhouette_volumes(previous).map(|bounds| Target {
                id: ActorId(id as u16),
                bounds,
                delta,
            }),
        );
    }

    pub fn enemy_fire(
        &mut self,
        actor: usize,
        tick: u64,
        origin: [i32; 3],
        target: [i32; 3],
    ) -> Result<bool, SpawnError> {
        let ammo = &mut self.enemy_ammo[actor];
        if tick < ammo.ready {
            return Ok(false);
        }
        if ammo.magazine == 0 {
            if ammo.reserve != 0 {
                ammo.magazine = ammo.reserve.min(6);
                ammo.reserve -= ammo.magazine;
                ammo.ready = tick + 45;
            }
            return Ok(false);
        }
        let vector: [i64; 3] = std::array::from_fn(|i| i64::from(target[i] - origin[i]));
        let length = vector
            .into_iter()
            .map(|v| v * v)
            .sum::<i64>()
            .isqrt()
            .max(1);
        let profile = self.config.umbral;
        let attack = self.next_attack;
        let next = attack.checked_add(1).ok_or(SpawnError::ExhaustedIds)?;
        self.flights.spawn(Shot {
            owner: ActorId(actor as u16),
            weapon: Weapon::Umbral,
            attack,
            origin,
            velocity: vector.map(|v| (v * i64::from(profile.speed) / length) as i32),
            gravity: profile.gravity,
            lifetime: profile.lifetime,
            range: 1024,
            // Whole-HP damage reproduces one legacy Stalker damage unit at 100 HP.
            damage: 2000,
        })?;
        self.next_attack = next;
        ammo.magazine -= 1;
        ammo.ready = tick + 30;
        Ok(true)
    }

    pub fn fire(
        &mut self,
        native: native_core::Weapon,
        aim: Aim,
        offsets: (i16, i16),
        fraction: (f64, f64),
        ads: bool,
    ) -> Result<(), SpawnError> {
        let weapon = self.weapon(native);
        let profile = self.config.profile(weapon).expect("ranged weapon");
        let count = if weapon == Weapon::Sima {
            self.config.sima_pellets
        } else {
            1
        };
        let attack = self.next_attack;
        self.next_attack = attack.checked_add(1).ok_or(SpawnError::ExhaustedIds)?;
        let reference = Config::default()
            .profile(if weapon == Weapon::Mp5 {
                Weapon::Estrato
            } else {
                weapon
            })
            .expect("ranged weapon");
        let (width, divisor) = if ads {
            (profile.ads_spread, reference.ads_spread)
        } else {
            (profile.hip_spread, reference.hip_spread)
        };
        let convert = |offset| {
            (i32::from(offset) * i32::from(width) / i32::from(divisor.max(1))).clamp(-256, 256)
                as i16
        };
        let spread = (convert(offsets.0), convert(offsets.1));
        let make = |pellet: u16| {
            let distribute = (2 * pellet as i16 + 1 - count as i16) / 2;
            let aim_offset = (
                spread.0 + distribute,
                spread.1 + (pellet % 2) as i16 - if count == 1 { 0 } else { 1 },
            );
            let end = native_core::shot_endpoint(native, aim, aim_offset, fraction);
            let diff: [i64; 3] = std::array::from_fn(|i| i64::from(end[i]) - i64::from(aim.eye[i]));
            let length = diff.into_iter().map(|v| v * v).sum::<i64>().isqrt().max(1);
            Shot {
                owner: PLAYER,
                weapon,
                attack,
                origin: aim.eye,
                velocity: diff.map(|v| (v * i64::from(profile.speed) / length) as i32),
                gravity: profile.gravity,
                lifetime: profile.lifetime,
                range: u32::from(profile.range),
                damage: if weapon == Weapon::Sima {
                    self.config.pellet_damage(pellet).expect("pellet index")
                } else {
                    u32::from(profile.damage)
                },
            }
        };
        let mut shots = [make(0); 32];
        for (index, shot) in shots
            .iter_mut()
            .take(usize::from(count))
            .enumerate()
            .skip(1)
        {
            *shot = make(index as u16);
        }
        self.flights.spawn_group(&shots[..usize::from(count)])?;
        Ok(())
    }
}

#[cfg(test)]
mod recovery_tests {
    use super::*;

    #[test]
    fn configured_recovery_obeys_delay_duration_and_lethal_priority() {
        let mut recovery = EntityRecovery {
            maximum: 7500,
            damage: None,
        };
        let mut health = Health(2500);
        recovery.hurt(10, health);
        recovery.step(292, &mut health);
        assert_eq!(health.0, 2500);
        recovery.step(343, &mut health);
        assert_eq!(health.0, 5000);
        health.apply(1000);
        recovery.hurt(344, health);
        recovery.step(626, &mut health);
        assert_eq!(health.0, 4000);
        recovery.step(728, &mut health);
        assert_eq!(health.0, 7500);
        health.apply(8000);
        recovery.hurt(729, health);
        recovery.step(2000, &mut health);
        assert_eq!(health.0, 0);
    }
}
