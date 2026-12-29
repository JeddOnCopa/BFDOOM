use crate::{native_map::Family, settings};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Compiler {
    pub health: u16,
    pub damage: u16,
    pub attack_range: u16,
    pub phase_health: u16,
    pub phase1_turns: u16,
    pub phase2_turns: u16,
    pub step_turns: u16,
    pub half_width: u16,
    pub height: u16,
}
impl Default for Compiler {
    fn default() -> Self {
        Self {
            health: 12,
            damage: 2,
            attack_range: 256,
            phase_health: 6,
            phase1_turns: 3,
            phase2_turns: 1,
            step_turns: 2,
            half_width: 87,
            height: 317,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub compiler: Compiler,
    pub health: [u8; 3],
    pub damage: [u8; 3],
    pub patrol_step: [i16; 3],
    pub attack_range: [u16; 3],
    pub cadence_ticks: [u16; 3],
    pub half_width: [u8; 3],
    pub height: [u16; 3],
    pub detection_range: u16,
    pub search_ticks: u16,
    pub search_step: i16,
    pub chase_step: i16,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            compiler: Compiler::default(),
            health: [2, 2, 5],
            damage: [1, 1, 2],
            patrol_step: [6, 18, 18],
            attack_range: [256; 3],
            cadence_ticks: [30; 3],
            half_width: [54; 3],
            height: [200; 3],
            detection_range: 1280,
            search_ticks: 150,
            search_step: 5,
            chase_step: 8,
        }
    }
}
impl Config {
    pub(crate) fn slot(family: Family) -> usize {
        match family {
            Family::Sentry => 0,
            Family::Stalker => 1,
            Family::Tank => 2,
            Family::Boss => 3,
        }
    }
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut c = Self::default();
        settings::entries(source, |table, key, raw| {
            if table.is_empty() && key == "schema_version" {
                return settings::schema(raw);
            }
            if table == "compiler" {
                match key {
                    "health" => c.compiler.health = settings::integer(raw, 2, 25)?,
                    "damage" => c.compiler.damage = settings::integer(raw, 1, 5)?,
                    "attack_range" => c.compiler.attack_range = settings::integer(raw, 32, 1024)?,
                    "phase_health" => c.compiler.phase_health = settings::integer(raw, 1, 24)?,
                    "phase1_turns" => c.compiler.phase1_turns = settings::integer(raw, 1, 20)?,
                    "phase2_turns" => c.compiler.phase2_turns = settings::integer(raw, 1, 20)?,
                    "step_turns" => c.compiler.step_turns = settings::integer(raw, 1, 20)?,
                    "half_width" => c.compiler.half_width = settings::integer(raw, 16, 110)?,
                    "height" => c.compiler.height = settings::integer(raw, 48, 394)?,
                    _ => return Err("unknown Compiler setting".into()),
                }
                return Ok(());
            }
            let slot = match table {
                "sentinel" => 0,
                "stalker" => 1,
                "tank" => 2,
                _ => return Err("familia desconocida".into()),
            };
            let n = |lo, hi| settings::integer(raw, lo, hi);
            match key {
                "health" => c.health[slot] = n(1, 25)? as u8,
                "damage" => c.damage[slot] = n(1, 5)? as u8,
                "patrol_step" => c.patrol_step[slot] = n(1, 24)? as i16,
                "attack_range" => c.attack_range[slot] = n(32, 1024)?,
                "cadence_ticks" => c.cadence_ticks[slot] = n(1, 600)?,
                "half_width" => c.half_width[slot] = n(16, 96)? as u8,
                "height" => c.height[slot] = n(48, 256)?,
                "detection_range" if slot == 0 => c.detection_range = n(128, 4096)?,
                "search_ticks" if slot == 0 => c.search_ticks = n(1, 3600)?,
                "search_step" if slot == 0 => c.search_step = n(1, 24)? as i16,
                "chase_step" if slot == 0 => c.chase_step = n(1, 24)? as i16,
                _ => return Err("parámetro desconocido o no aplicable".into()),
            }
            Ok(())
        })?;
        if c.compiler.phase_health >= c.compiler.health {
            return Err("[compiler].phase_health must be below health".into());
        }
        if c.attack_range[0] > c.detection_range {
            return Err("[sentinel].attack_range supera detection_range".into());
        }
        Ok(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_native_enemy_values() {
        assert_eq!(
            Config::parse(include_str!("../../config/enemies.toml")).unwrap(),
            Config::default()
        );
        assert!(Config::parse("schema_version=2").is_err());
        assert!(Config::parse("schema_version=1\n[tank]\nhealth=0")
            .unwrap_err()
            .contains("[tank].health"));
        assert!(Config::parse("schema_version=1\n[stalker]\nsearch_ticks=60").is_err());
    }
}
