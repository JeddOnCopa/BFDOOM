//! Experimental balance. A tick is 1/60 s and a distance unit is 1/256 tile.
use crate::{ballistics::Weapon, settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    pub damage: u16,
    pub speed: u16,
    pub range: u16,
    pub gravity: u16,
    pub lifetime: u16,
    pub cooldown: u16,
    pub hip_spread: u16,
    pub ads_spread: u16,
    pub ads_ticks: u16,
    pub stride: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regeneration {
    Never,
    PlayerTiming,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub sima: Profile,
    pub sima_pellets: u16,
    pub linde_damage: u16,
    pub mp5_reload_ticks: u16,
    pub enemy_health: [u32; 3],
    pub umbral: Profile,
    pub estrato: Profile,
    pub mp5: Profile,
    pub compiler_health: u32,
    pub compiler_stalker_speed_percent: u16,
    pub regeneration: [Regeneration; 4],
    pub compiler_reserves: [u16; 2],
}

impl Default for Config {
    fn default() -> Self {
        Self {
            umbral: Profile {
                damage: 1875,
                speed: 140,
                range: 3000,
                gravity: 0,
                lifetime: 40,
                cooldown: 12,
                hip_spread: 60,
                ads_spread: 22,
                ads_ticks: 7,
                stride: 12,
            },
            estrato: Profile {
                damage: 3750,
                speed: 192,
                range: 6200,
                gravity: 0,
                lifetime: 48,
                cooldown: 6,
                hip_spread: 148,
                ads_spread: 12,
                ads_ticks: 12,
                stride: 10,
            },
            mp5: Profile {
                damage: 2500,
                speed: 128,
                range: 3900,
                gravity: 0,
                lifetime: 48,
                cooldown: 4,
                hip_spread: 46,
                ads_spread: 20,
                ads_ticks: 6,
                stride: 14,
            },
            sima: Profile {
                damage: 7500,
                speed: 148,
                range: 2500,
                gravity: 0,
                lifetime: 40,
                cooldown: 30,
                hip_spread: 170,
                ads_spread: 110,
                ads_ticks: 10,
                stride: 10,
            },
            sima_pellets: 6,
            linde_damage: 7000,
            mp5_reload_ticks: 42,
            enemy_health: [15_000, 7_500, 37_500],
            compiler_health: 800_000,
            compiler_stalker_speed_percent: 50,
            regeneration: [Regeneration::Never; 4],
            compiler_reserves: [360; 2],
        }
    }
}

impl Config {
    pub fn profile(self, weapon: Weapon) -> Option<Profile> {
        match weapon {
            Weapon::Umbral => Some(self.umbral),
            Weapon::Estrato => Some(self.estrato),
            Weapon::Mp5 => Some(self.mp5),
            Weapon::Sima => Some(self.sima),
            Weapon::Linde => None,
        }
    }

    pub fn damage(self, weapon: Weapon) -> u32 {
        self.profile(weapon)
            .map_or(u32::from(self.linde_damage), |profile| {
                u32::from(profile.damage)
            })
    }

    pub fn health(self, family: crate::native_map::Family) -> u32 {
        match family {
            crate::native_map::Family::Sentry => self.enemy_health[0],
            crate::native_map::Family::Stalker => self.enemy_health[1],
            crate::native_map::Family::Tank => self.enemy_health[2],
            crate::native_map::Family::Boss => self.compiler_health,
        }
    }

    /// First remainder indices receive one extra hundredth, independent of their target.
    pub fn pellet_damage(self, index: u16) -> Option<u32> {
        (index < self.sima_pellets && self.sima_pellets > 0).then(|| {
            u32::from(
                self.sima.damage / self.sima_pellets
                    + u16::from(index < self.sima.damage % self.sima_pellets),
            )
        })
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut config = Self::default();
        settings::entries(text, |table, key, raw| {
            let bounded = |lo, hi| settings::integer(raw, lo, hi);
            if table.is_empty() && key == "schema_version" {
                return if raw == "2" {
                    Ok(())
                } else {
                    Err("se requiere schema_version = 2 (centesimas)".into())
                };
            }
            if key == "regeneration" {
                let slot = match table {
                    "sentinel" => 0,
                    "stalker" => 1,
                    "tank" => 2,
                    "compiler" => 3,
                    _ => return Err("familia desconocida".into()),
                };
                config.regeneration[slot] = match raw {
                    "\"never\"" => Regeneration::Never,
                    "\"player_timing\"" if slot != 3 => Regeneration::PlayerTiming,
                    _ => {
                        return Err(
                            "politica incompatible: los jefes convencionales no regeneran".into(),
                        )
                    }
                };
                return Ok(());
            }
            if table == "compiler" {
                match key {
                    "estrato_reserve" => {
                        config.compiler_reserves[0] = bounded(0, 4000)?;
                        return Ok(());
                    }
                    "mp5_reserve" => {
                        config.compiler_reserves[1] = bounded(0, 4000)?;
                        return Ok(());
                    }
                    _ => (),
                }
            }
            if table == "compiler" && key == "stalker_speed_percent" {
                config.compiler_stalker_speed_percent = bounded(1, 100)?;
                return Ok(());
            }
            if key == "health_hp" {
                let health = u32::from(bounded(1, 20_000)?) * 100;
                match table {
                    "sentinel" => config.enemy_health[0] = health,
                    "stalker" => config.enemy_health[1] = health,
                    "tank" => config.enemy_health[2] = health,
                    "compiler" => config.compiler_health = health,
                    _ => return Err("familia desconocida".into()),
                }
                return Ok(());
            }
            if table == "linde" && key == "damage_hundredths" {
                config.linde_damage = bounded(1, 60_000)?;
                return Ok(());
            }
            if table == "mp5" && key == "reload_ticks" {
                config.mp5_reload_ticks = bounded(10, 120)?;
                return Ok(());
            }
            if table == "sima" && key == "pellets" {
                config.sima_pellets = bounded(1, 32)?;
                return Ok(());
            }
            let profile = match table {
                "sima" => &mut config.sima,
                "umbral" => &mut config.umbral,
                "estrato" => &mut config.estrato,
                "mp5" => &mut config.mp5,
                _ => return Err("tabla desconocida".into()),
            };
            match key {
                "damage_hundredths" => profile.damage = bounded(1, 60_000)?,
                "speed" => profile.speed = bounded(8, 1024)?,
                "range" => profile.range = bounded(64, 16384)?,
                "gravity" => profile.gravity = bounded(0, 16)?,
                "lifetime" => profile.lifetime = bounded(1, 600)?,
                "cooldown_ticks" if table != "mp5" => profile.cooldown = bounded(3, 120)?,
                "hip_spread" => profile.hip_spread = bounded(0, 256)?,
                "ads_spread" => profile.ads_spread = bounded(0, 256)?,
                "ads_ticks" => profile.ads_ticks = bounded(1, 60)?,
                "stride" => profile.stride = bounded(1, 32)?,
                _ => return Err("clave desconocida o derivada".into()),
            }
            Ok(())
        })?;
        if config.estrato.cooldown % 3 != 0 {
            return Err("Estrato requiere cadencia divisible por 3 ticks para derivar MP5".into());
        }
        config.mp5.cooldown = config.estrato.cooldown / 3 * 2;
        if config.mp5.speed >= config.estrato.speed
            || config.mp5.hip_spread >= config.estrato.hip_spread
            || config.estrato.ads_spread >= config.mp5.ads_spread
            || config.mp5.ads_ticks >= config.estrato.ads_ticks
            || config.mp5.stride <= config.estrato.stride
            || config.estrato.range <= config.mp5.range
        {
            return Err("el perfil contradice la identidad relativa MP5/Estrato".into());
        }
        if [config.umbral, config.estrato, config.mp5, config.sima]
            .into_iter()
            .any(|p| p.ads_spread > p.hip_spread)
        {
            return Err("la dispersión ADS no puede superar a la de cadera".into());
        }
        if config.sima.damage < config.sima_pellets {
            return Err("Sima requiere una centesima por perdigon como minimo".into());
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixture_and_relationships_are_validated() {
        assert_eq!(
            Config::parse(include_str!("../../config/ballistics.toml")).unwrap(),
            Config::default()
        );
        assert!(Config::parse("schema_version=2\n[mp5]\nspeed=192").is_err());
        assert!(Config::parse("schema_version=2\n[mp5]\ncooldown_ticks=4").is_err());
        assert!(Config::parse("schema_version=2\n[estrato]\ncooldown_ticks=8").is_err());
        let cfg = Config::parse("schema_version=2\n[estrato]\ncooldown_ticks=9").unwrap();
        assert_eq!((cfg.estrato.cooldown, cfg.mp5.cooldown), (9, 6));
    }
}

#[cfg(test)]
mod checkpoint_two_tests {
    use super::*;
    use crate::{ballistics::Health, native_map::Family};

    #[test]
    fn each_cell_of_the_approved_impact_matrix_has_an_exact_death_boundary() {
        let config = Config::default();
        let families = [Family::Stalker, Family::Sentry, Family::Tank, Family::Boss];
        for (weapon, expected) in [
            (Weapon::Umbral, [4, 8, 20, 427]),
            (Weapon::Estrato, [2, 4, 10, 214]),
            (Weapon::Sima, [1, 2, 5, 107]),
            (Weapon::Mp5, [3, 6, 15, 320]),
            (Weapon::Linde, [2, 3, 6, 115]),
        ] {
            for (family, impacts) in families.into_iter().zip(expected) {
                let mut health = Health(config.health(family));
                let damage = config.damage(weapon);
                for _ in 1..impacts {
                    health.apply(damage);
                    assert!(health.0 > 0, "{weapon:?} killed {family:?} too soon");
                }
                health.apply(damage);
                assert_eq!(health.0, 0, "{weapon:?} failed to kill {family:?}");
                assert_eq!(health.apply(damage), 0);
            }
        }
        assert_eq!(config.health(Family::Boss), 800_000);
        assert_eq!(
            config.damage(Weapon::Estrato) / u32::from(config.estrato.cooldown),
            config.damage(Weapon::Mp5) / u32::from(config.mp5.cooldown)
        );
    }

    #[test]
    fn pellet_remainders_are_conserved_for_every_experimental_count() {
        let mut cfg = Config::default();
        for count in 1..=32 {
            cfg.sima_pellets = count;
            let parts: Vec<_> = (0..count)
                .map(|index| cfg.pellet_damage(index).unwrap())
                .collect();
            assert_eq!(parts.iter().sum::<u32>(), 7500);
            assert!(parts
                .windows(2)
                .all(|pair| pair[0] >= pair[1] && pair[0] - pair[1] <= 1));
            assert_eq!(cfg.pellet_damage(count), None);
        }
        assert!(Config::parse("schema_version=1\n[umbral]\ndamage_tenths=30").is_err());
    }
}
