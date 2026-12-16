//! Session-level settings for the Precision Update movement controller.

use std::{collections::BTreeMap, fs, io, path::Path};

const DEFAULT: &str = include_str!("../../config/movement.default.toml");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MovementConfig {
    pub(crate) walk_speed_percent: i32,
    pub(crate) sprint_divisor: i8,
    pub(crate) crouch_divisor: i8,
    pub(crate) slide_ticks: u8,
    pub(crate) slide_fast_divisor: i8,
    pub(crate) slide_slow_divisor: i8,
}

impl Default for MovementConfig {
    fn default() -> Self {
        Self {
            walk_speed_percent: 100,
            sprint_divisor: 43,
            crouch_divisor: 2,
            slide_ticks: 13,
            slide_fast_divisor: 36,
            slide_slow_divisor: 54,
        }
    }
}

impl MovementConfig {
    pub fn load(explicit: Option<&Path>) -> io::Result<Self> {
        let path = match explicit {
            Some(path) => path.to_owned(),
            None => std::env::current_exe()?
                .with_file_name("config")
                .join("movement.toml"),
        };
        let config = match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|message| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {message}", path.display()),
                )
            })?,
            Err(error) if explicit.is_none() && error.kind() == io::ErrorKind::NotFound => {
                eprintln!(
                    "{}: missing, using embedded Precision Update profile",
                    path.display()
                );
                Self::parse(DEFAULT).expect("embedded movement profile is valid")
            }
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!("{}: {error}", path.display()),
                ))
            }
        };
        eprintln!("movement schema=1 {} {config:?}", path.display());
        Ok(config)
    }

    /// Parse the schema's bare integer fields and dotted tables.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut values = BTreeMap::new();
        let mut tables = std::collections::BTreeSet::new();
        let mut table = "";
        for (line, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let raw = raw.split('#').next().unwrap_or_default().trim();
            if raw.is_empty() {
                continue;
            }
            if let Some(name) = raw
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
            {
                if !matches!(
                    name,
                    "player.movement" | "player.sprint" | "player.crouch" | "player.slide"
                ) || !tables.insert(name)
                {
                    return Err(format!(
                        "line {}: unknown or repeated table {name}",
                        line + 1
                    ));
                }
                table = name;
                continue;
            }
            let (key, value) = raw
                .split_once('=')
                .ok_or_else(|| format!("line {}: expected key = value", line + 1))?;
            let key = format!("{table}/{}", key.trim());
            if values.insert(key.clone(), value.trim()).is_some() {
                return Err(format!("{key}: duplicate parameter"));
            }
        }
        let mut read = |key: &str, low: i32, high: i32| -> Result<i32, String> {
            let value = values
                .remove(key)
                .ok_or_else(|| format!("{key}: missing parameter"))?;
            let digits = value.strip_prefix('+').unwrap_or(value);
            if digits.is_empty()
                || (digits.starts_with('0') && digits.len() > 1)
                || !digits.bytes().all(|byte| byte.is_ascii_digit())
            {
                return Err(format!("{key}: expected a decimal integer"));
            }
            value
                .parse::<i32>()
                .ok()
                .filter(|value| (low..=high).contains(value))
                .ok_or_else(|| format!("{key}: expected {low}..={high}"))
        };
        read("/schema_version", 1, 1)?;
        let config = Self {
            walk_speed_percent: read("player.movement/walk_speed_percent", 50, 150)?,
            sprint_divisor: read("player.sprint/divisor", 16, 64)? as i8,
            crouch_divisor: read("player.crouch/intent_divisor", 1, 8)? as i8,
            slide_ticks: read("player.slide/duration_ticks", 8, 60)? as u8,
            slide_fast_divisor: read("player.slide/fast_divisor", 16, 64)? as i8,
            slide_slow_divisor: read("player.slide/slow_divisor", 16, 64)? as i8,
        };
        if let Some(key) = values.keys().next() {
            return Err(format!("{key}: unknown parameter"));
        }
        if config.slide_fast_divisor > config.slide_slow_divisor {
            return Err("player.slide/slow_divisor must be at least fast_divisor".into());
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_profiles_as_a_unit() {
        assert_eq!(
            MovementConfig::parse(DEFAULT).unwrap(),
            MovementConfig::default()
        );
        assert_eq!(
            MovementConfig::parse(&DEFAULT.replace("percent = 100", "percent = 110"))
                .unwrap()
                .walk_speed_percent,
            110
        );
        for (before, after) in [
            ("version = 1", "version = 2"),
            ("percent = 100", "percent = 0"),
            ("percent = 100", "percent = 150.5"),
            ("percent = 100", "percent = 0100"),
            ("percent = 100", "percent = 151"),
            ("percent = 100", "unknown = 100"),
            ("slow_divisor = 54", "slow_divisor = 16"),
            ("duration_ticks = 13", "duration_ticks = 7"),
            ("divisor = 43", "broken"),
        ] {
            assert!(
                MovementConfig::parse(&DEFAULT.replace(before, after)).is_err(),
                "{after}"
            );
        }
        assert!(MovementConfig::parse("").is_err());
        assert!(MovementConfig::load(Some(Path::new("nonexistent-movement-file.toml"))).is_err());
    }
}
