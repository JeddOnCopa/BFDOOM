//! Salud regenerativa optativa. Todos los tiempos funcionales se expresan en ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub enabled: bool,
    pub maximum: u8,
    pub delay: u64,
    pub duration: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            maximum: 100,
            delay: 282,
            duration: 102,
        }
    }
}
impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut config = Self::default();
        let mut seen = std::collections::BTreeSet::new();
        let mut section = "";
        for (index, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                continue;
            }
            let error = || format!("Configuración de salud inválida en línea {}", index + 1);
            if matches!(line, "[player.health]" | "[player.health.regeneration]") {
                if !seen.insert(line) {
                    return Err(error());
                }
                section = line;
                continue;
            }
            let (key, value) = line.split_once('=').ok_or_else(error)?;
            let (key, value) = (key.trim(), value.trim());
            if !seen.insert(key) {
                return Err(error());
            }
            let ticks = || {
                value
                    .parse::<u64>()
                    .ok()
                    .filter(|n| (1..=60_000).contains(n))
                    .map(|ms| (ms * 60).div_ceil(1000))
                    .ok_or_else(error)
            };
            match (section, key) {
                ("", "schema_version") if value == "1" => (),
                ("[player.health]", "maximum") => {
                    let max=value.parse::<u8>().ok().filter(|v|(5..=250).contains(v)&&v%5==0)
                        .ok_or_else(||format!("[player.health].maximum: se requiere un múltiplo de 5 entre 5 y 250, línea {}",index+1))?;
                    config.maximum = max;
                }
                ("[player.health.regeneration]", "enabled") => {
                    config.enabled = value.parse().map_err(|_| error())?
                }
                ("[player.health.regeneration]", "delay_ms") => config.delay = ticks()?,
                ("[player.health.regeneration]", "duration_ms") => config.duration = ticks()?,
                ("[player.health.regeneration]", "mode")
                    if value == "\"missing_health_proportional\"" =>
                {
                    ()
                }
                _ => return Err(error()),
            }
        }
        if !seen.contains("schema_version") {
            return Err("Falta schema_version = 1".into());
        }
        Ok(config)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Full,
    Waiting,
    Recovering {
        elapsed: u64,
        duration: u64,
        initial: u8,
    },
    Dead,
}

pub(crate) struct Recovery {
    config: Config,
    last_damage: Option<u64>,
    initial: Option<u8>,
    pub(crate) phase: Phase,
}
impl Recovery {
    pub(crate) fn new(config: Config) -> Self {
        Self {
            config,
            last_damage: None,
            initial: None,
            phase: Phase::Full,
        }
    }
    pub(crate) fn tick(&mut self, tick: u64, hp: u8, damaged: bool) -> u8 {
        if hp == 0 {
            self.phase = Phase::Dead;
            self.last_damage = None;
            self.initial = None;
            return 0;
        }
        if hp == self.config.maximum {
            self.phase = Phase::Full;
            self.last_damage = None;
            self.initial = None;
            return hp;
        }
        if damaged {
            self.phase = Phase::Waiting;
            self.last_damage = Some(tick);
            self.initial = None;
            return hp;
        }
        let Some(start) = self.last_damage else {
            return hp;
        };
        let elapsed = tick.saturating_sub(start);
        if elapsed < self.config.delay {
            return hp;
        }
        let elapsed = (elapsed - self.config.delay).min(self.config.duration);
        let initial = *self.initial.get_or_insert(hp);
        let recovered =
            (u64::from(self.config.maximum - initial) * elapsed / self.config.duration) as u8;
        let hp = hp.max(initial + recovered);
        if hp == self.config.maximum {
            self.phase = Phase::Full;
            self.last_damage = None;
            self.initial = None;
        } else {
            self.phase = Phase::Recovering {
                elapsed,
                duration: self.config.duration,
                initial,
            };
        }
        hp
    }
}

/// [desaturation, red, violet, reserved]. Death advances in presentation time only.
pub fn damage_grade(
    phase: Option<Phase>,
    hp: u8,
    pulse: f32,
    death: Option<f32>,
    reduced: bool,
) -> [f32; 4] {
    let mild = if reduced { 0.63 } else { 1. };
    let desat = |hp: u8| ((50. - f32::from(hp)) / 30.).clamp(0., 1.) * 0.94;
    match phase {
        None | Some(Phase::Full) => [0.; 4],
        Some(Phase::Waiting) => [desat(hp) * mild, pulse * mild, 0., 0.],
        Some(Phase::Recovering {
            elapsed,
            duration,
            initial,
        }) => {
            let progress = elapsed as f32 / duration as f32;
            let red = if initial <= 20 {
                (1. - (progress * 2. - 1.).abs()) * 0.55
            } else {
                0.
            };
            [desat(initial) * (1. - progress) * mild, red * mild, 0., 0.]
        }
        Some(Phase::Dead) => {
            let progress = (death.unwrap_or_default() / 1.5).clamp(0., 1.);
            [
                (0.94 + progress * 0.06) * mild,
                0.,
                ((progress - 0.45) / 0.55).clamp(0., 1.) * mild,
                0.,
            ]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn regen_boundary_and_interruptions() {
        for damage in [20, 40, 80] {
            let mut r = Recovery::new(Config::default());
            let initial = 100 - damage;
            assert_eq!(r.tick(7, initial, true), initial);
            for tick in 8..289 {
                assert_eq!(r.tick(tick, initial, false), initial);
            }
            assert_eq!(r.phase, Phase::Waiting);
            assert_eq!(r.tick(289, initial, false), initial);
            assert!(matches!(r.phase, Phase::Recovering { elapsed: 0, .. }));
            assert!(r.tick(390, initial, false) < 100);
            assert_eq!(r.tick(391, initial, false), 100);
            assert_eq!(r.phase, Phase::Full);
        }
        let mut r = Recovery::new(Config::default());
        r.tick(1, 60, true);
        r.tick(283, 60, false);
        assert_eq!(r.tick(334, 60, false), 80);
        assert_eq!(r.tick(335, 60, true), 60);
        assert_eq!(r.tick(616, 60, false), 60);
        assert_eq!(r.tick(719, 0, true), 0);
        assert_eq!(r.tick(900, 0, false), 0);
        assert_eq!(r.phase, Phase::Dead);
    }
    #[test]
    fn regen_configuration_is_versioned_and_rounds_up() {
        let c = Config::parse(include_str!("../../config/health.toml")).unwrap();
        assert_eq!(c, Config::default());
        assert_eq!(
            Config::parse("schema_version=1\n[player.health.regeneration]\ndelay_ms=11")
                .unwrap()
                .delay,
            1
        );
        assert!(Config::parse("schema_version=2").is_err());
        assert!(
            Config::parse("schema_version=1\n[player.health.regeneration]\nduration_ms=0").is_err()
        );
    }
}
