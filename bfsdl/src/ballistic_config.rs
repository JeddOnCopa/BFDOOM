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
pub struct Config {
    pub umbral: Profile,
    pub estrato: Profile,
    pub mp5: Profile,
    pub compiler_health: u32,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            umbral: Profile {
                damage: 30,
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
                damage: 25,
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
                damage: 19,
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
            compiler_health: 80_000,
        }
    }
}

impl Config {
    pub fn profile(self, weapon: Weapon) -> Option<Profile> {
        match weapon {
            Weapon::Umbral => Some(self.umbral),
            Weapon::Estrato => Some(self.estrato),
            Weapon::Mp5 => Some(self.mp5),
            Weapon::Sima => None,
        }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut config = Self::default();
        settings::entries(text, |table, key, raw| {
            let bounded = |lo, hi| settings::integer(raw, lo, hi);
            if table.is_empty() && key == "schema_version" {
                return settings::schema(raw);
            }
            if table == "compiler" && key == "health_hp" {
                config.compiler_health = u32::from(bounded(1, 20_000)?) * 10;
                return Ok(());
            }
            let profile = match table {
                "umbral" => &mut config.umbral,
                "estrato" => &mut config.estrato,
                "mp5" => &mut config.mp5,
                _ => return Err("tabla desconocida".into()),
            };
            match key {
                "damage_tenths" => profile.damage = bounded(1, 1000)?,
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
        if [config.umbral, config.estrato, config.mp5]
            .into_iter()
            .any(|p| p.ads_spread > p.hip_spread)
        {
            return Err("la dispersión ADS no puede superar a la de cadera".into());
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
        assert!(Config::parse("schema_version=1\n[mp5]\nspeed=192").is_err());
        assert!(Config::parse("schema_version=1\n[mp5]\ncooldown_ticks=4").is_err());
        assert!(Config::parse("schema_version=1\n[estrato]\ncooldown_ticks=8").is_err());
        let cfg = Config::parse("schema_version=1\n[estrato]\ncooldown_ticks=9").unwrap();
        assert_eq!((cfg.estrato.cooldown, cfg.mp5.cooldown), (9, 6));
    }
}
