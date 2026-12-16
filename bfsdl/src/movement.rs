//! Native mobility configuration and fixed-step stamina accounting.
use std::{fmt, fs, io, path::Path};

const DEFAULT: &str = include_str!("../../config/movement.default.toml");
const HZ: f64 = 60.0;

#[derive(Clone, Copy, Debug)]
pub struct Movement {
    pub(crate) walk: f64,
    pub(crate) sprint: f64,
    pub(crate) crouch: f64,
    pub(crate) initial: f64,
    pub(crate) distance: f64,
    pub(crate) minimum: u32,
    pub(crate) curve: [f64; 4],
    pub(crate) capacity: u32,
    pub(crate) bonus: u32,
    pub(crate) refill: u32,
    pub(crate) delay: u32,
    pub(crate) slide_ticks: u8,
}

impl Default for Movement {
    fn default() -> Self {
        Self::parse(DEFAULT).expect("embedded movement defaults")
    }
}

impl Movement {
    pub fn load(explicit: Option<&Path>) -> io::Result<Self> {
        let path = match explicit {
            Some(path) => path.to_owned(),
            None => std::env::current_exe()?
                .with_file_name("config")
                .join("movement.toml"),
        };
        match fs::read_to_string(&path) {
            Ok(text) => Self::parse(&text).map_err(|message| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{}: {message}", path.display()),
                )
            }),
            Err(error) if explicit.is_none() && error.kind() == io::ErrorKind::NotFound => {
                eprintln!(
                    "{} missing; using embedded movement defaults",
                    path.display()
                );
                Ok(Self::default())
            }
            Err(error) => Err(io::Error::new(
                error.kind(),
                format!("{}: {error}", path.display()),
            )),
        }
    }

    /// The v1 profile uses numeric scalars and a four-element inline array.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut values = std::collections::BTreeMap::new();
        let mut tables = std::collections::BTreeSet::new();
        let mut table = "";
        for (line, raw) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let raw = raw.split('#').next().unwrap_or_default().trim();
            if raw.is_empty() {
                continue;
            }
            if let Some(name) = raw.strip_prefix('[').and_then(|v| v.strip_suffix(']')) {
                if !matches!(name, "player.movement" | "player.slide" | "player.stamina")
                    || !tables.insert(name)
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
        let mut take = |key: &str| {
            values
                .remove(key)
                .ok_or_else(|| format!("{key}: missing parameter"))
        };
        if take("/schema_version")? != "1" {
            return Err("schema_version: expected 1".into());
        }
        let number = |key: &str, raw: &str, low: f64, high: f64| -> Result<f64, String> {
            let parsed = raw
                .parse::<f64>()
                .map_err(|_| format!("{key}: expected decimal number"))?;
            if raw.starts_with('.') || raw.ends_with('.') || !(low..=high).contains(&parsed) {
                return Err(format!(
                    "{key}: expected a finite decimal in {low}..={high}"
                ));
            }
            Ok(parsed)
        };
        let mut scalar = |key: &str, low, high| number(key, take(key)?, low, high);
        let walk = scalar("player.movement/walk_speed", 0.05, 8.0)?;
        let sprint = scalar("player.movement/sprint_speed", 0.05, 8.0)?;
        let crouch = scalar("player.movement/crouch_speed", 0.05, 8.0)?;
        let initial = scalar("player.movement/slide_initial_speed", 0.05, 8.0)?;
        let distance = scalar("player.movement/slide_target_distance", 0.05, 8.0)?;
        let minimum = (HZ
            * scalar(
                "player.movement/slide_minimum_sprint_seconds",
                1.0 / HZ,
                60.0,
            )?)
        .ceil() as u32;
        let capacity =
            (HZ * scalar("player.stamina/maximum_sprint_seconds", 1.0 / HZ, 60.0)?).round() as u32;
        let bonus =
            (HZ * scalar("player.stamina/slide_recovery_seconds", 1.0 / HZ, 60.0)?).round() as u32;
        let refill = (HZ * scalar("player.stamina/natural_recovery_seconds", 1.0 / HZ, 60.0)?)
            .round() as u32;
        let delay =
            (HZ * scalar("player.stamina/recovery_delay_seconds", 0.0, 60.0)?).round() as u32;
        let curve_raw = take("player.slide/speed_curve")?;
        let list = curve_raw
            .strip_prefix('[')
            .and_then(|v| v.strip_suffix(']'))
            .ok_or("speed_curve: expected inline array")?;
        let curve = list
            .trim_end()
            .trim_end_matches(',')
            .split(',')
            .map(|v| number("speed_curve", v.trim(), 0.05, 1.0))
            .collect::<Result<Vec<_>, _>>()?;
        let curve: [f64; 4] = curve
            .try_into()
            .map_err(|_| "speed_curve: expected exactly four phases")?;
        if curve[0] != 1.0 || curve.windows(2).any(|pair| pair[0] < pair[1]) {
            return Err("speed_curve: start at 1.0 and use nonincreasing values".into());
        }
        if !values.is_empty() {
            return Err(format!(
                "{}: unknown parameter",
                values.keys().next().unwrap()
            ));
        }
        if crouch > walk || walk >= sprint || sprint >= initial {
            return Err(
                "movement speeds: expected crouch <= walk < sprint < slide_initial_speed".into(),
            );
        }
        if minimum > capacity {
            return Err("slide_minimum_sprint_seconds exceeds maximum_sprint_seconds".into());
        }
        let average = curve.iter().sum::<f64>() / 4.0;
        let ticks = (distance * HZ / (initial * average)).ceil();
        if !(4.0..=255.0).contains(&ticks) {
            return Err(
                "slide_target_distance and speed_curve must yield 4..=255 slide ticks".into(),
            );
        }
        Ok(Self {
            walk,
            sprint,
            crouch,
            initial,
            distance,
            minimum,
            curve,
            capacity,
            bonus,
            refill,
            delay,
            slide_ticks: ticks as u8,
        })
    }

    /// Integrate equal-duration phases, clipping only the final fractional tick.
    pub(crate) fn slide_distance(self, elapsed: u8) -> f64 {
        let quarter = self.distance / (self.initial * self.curve.iter().sum::<f64>());
        let time = f64::from(elapsed) / HZ;
        (self
            .curve
            .iter()
            .enumerate()
            .map(|(phase, speed)| {
                (time - phase as f64 * quarter).clamp(0.0, quarter) * self.initial * speed
            })
            .sum::<f64>()
            * 256.0)
            .min(self.distance * 256.0)
    }
}

impl fmt::Display for Movement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The canonical description is also the profile identifier in diagnostics.
        write!(f, "movement-v1 walk={} sprint={} crouch={} initial={} distance={} curve={:?} minimum_ticks={} capacity_ticks={} bonus_ticks={} refill_ticks={} delay_ticks={} slide_ticks={}", self.walk, self.sprint, self.crouch, self.initial, self.distance, self.curve, self.minimum, self.capacity, self.bonus, self.refill, self.delay, self.slide_ticks)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_or_incomplete_profiles() {
        for (before, after) in [
            ("schema_version = 1", "schema_version = 2"),
            ("walk_speed = 0.50", "walk_speed = -0.50"),
            ("walk_speed = 0.50", "walk_speed = NaN"),
            ("walk_speed = 0.50", "walk_speed = 100.0"),
            ("walk_speed = 0.50", "walk_speed 0.50"),
            ("walk_speed = 0.50", "unknown = 0.50"),
            ("walk_speed = 0.50", ""),
            (
                "maximum_sprint_seconds = 6.00",
                "maximum_sprint_seconds = 0.50",
            ),
            ("1.0, 0.885714, 0.742857, 0.60", "1.0, 0.60, 0.75, 0.60"),
        ] {
            assert!(
                Movement::parse(&DEFAULT.replace(before, after)).is_err(),
                "{after}"
            );
        }
        assert!(Movement::parse("").is_err());
    }

    #[test]
    fn derives_profile_values_and_integrates_the_final_partial_tick() {
        let movement = Movement::default();
        assert_eq!(
            (movement.minimum, movement.capacity, movement.bonus),
            (60, 360, 180)
        );
        assert_eq!(movement.slide_ticks, 85);
        assert!(movement.slide_distance(84) < 512.0);
        assert!((movement.slide_distance(85) - 512.0).abs() < 1e-9);
        let custom = Movement::parse(
            &DEFAULT
                .replace(
                    "slide_target_distance = 2.00",
                    "slide_target_distance = 1.50",
                )
                .replace(
                    "slide_minimum_sprint_seconds = 1.00",
                    "slide_minimum_sprint_seconds = 2.00",
                )
                .replace(
                    "slide_recovery_seconds = 3.00",
                    "slide_recovery_seconds = 2.00",
                ),
        )
        .unwrap();
        assert_eq!(
            (custom.slide_ticks, custom.minimum, custom.bonus),
            (64, 120, 120)
        );
        assert!((custom.slide_distance(64) - 384.0).abs() < 1e-9);
    }
}
