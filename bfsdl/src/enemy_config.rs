use crate::native_map::Family;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub health: [u8; 3],
    pub damage: [u8; 3],
    pub patrol_step: [i16; 3],
}
impl Default for Config {
    fn default() -> Self {
        Self {
            health: [2, 2, 5],
            damage: [1, 1, 2],
            patrol_step: [6, 18, 18],
        }
    }
}
impl Config {
    pub(crate) fn slot(family: Family) -> usize {
        match family {
            Family::Sentry => 0,
            Family::Stalker => 1,
            Family::Tank => 2,
            Family::Boss => 2,
        }
    }
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut result = Self::default();
        let mut section = None;
        let mut seen = std::collections::BTreeSet::new();
        for (i, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let invalid = || format!("Configuración de enemigos inválida en línea {}", i + 1);
            if line.starts_with('[') {
                section = Some(match line {
                    "[sentinel]" => 0,
                    "[stalker]" => 1,
                    "[tank]" => 2,
                    _ => return Err(invalid()),
                });
                if !seen.insert((section, line)) {
                    return Err(invalid());
                }
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(invalid)?;
            let (key, value) = (key.trim(), value.trim());
            if !seen.insert((section, key)) {
                return Err(invalid());
            }
            let n = value.parse::<u8>().map_err(|_| invalid())?;
            match (section, key, n) {
                (None, "schema_version", 1) => (),
                (Some(slot), "health", 1..=25) => result.health[slot] = n,
                (Some(slot), "damage", 1..=5) => result.damage[slot] = n,
                (Some(slot @ (1 | 2)), "patrol_step", 1..=24) => {
                    result.patrol_step[slot] = i16::from(n)
                }
                _ => return Err(invalid()),
            }
        }
        if !seen.contains(&(None, "schema_version")) {
            return Err("Falta schema_version = 1".into());
        }
        Ok(result)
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
        assert!(Config::parse("schema_version=1\n[tank]\nhealth=0").is_err());
    }
}
