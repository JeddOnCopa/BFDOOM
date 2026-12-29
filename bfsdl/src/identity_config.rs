//! Configuración exclusivamente visual de Combat Identity.
use crate::{enemy_rig::Clip, regen_health::Phase, settings};
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animation {
    pub use_atlas: bool,
    clips: [Clip; 9],
    pub scale: f32,
    pub playback: f32,
    pub locomotion: f32,
    pub idle_ticks: u16,
    pub transition_ticks: u16,
    pub reaction_ticks: u16,
    pub defeat_ticks: u16,
    pub loop_idle: bool,
    pub loop_locomotion: bool,
}
impl Default for Animation {
    fn default() -> Self {
        Self {
            use_atlas: true,
            clips: Clip::ALL,
            scale: 1.,
            playback: 1.,
            locomotion: 2.8,
            idle_ticks: 90,
            transition_ticks: 5,
            reaction_ticks: 10,
            defeat_ticks: 25,
            loop_idle: true,
            loop_locomotion: true,
        }
    }
}
impl Animation {
    pub(crate) fn clip(self, state: Clip) -> Clip {
        self.clips[state as usize]
    }
}
fn clip_index(name: &str) -> Result<usize, String> {
    Clip::NAMES
        .iter()
        .position(|n| *n == name)
        .ok_or_else(|| format!("unknown AWS1 clip {name}"))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Visual {
    pub defeat_hue_shift: f32,
    pub significant: u8,
    pub critical: u8,
    pub desaturation: f32,
    pub damage_red: f32,
    pub recovery_red: f32,
    pub death_violet: f32,
    pub death_violet_start: f32,
    pub death_ms: u16,
    pub damage_ticks: u16,
    pub splat_opacity: f32,
    pub splat_reduced: f32,
    pub reduced_strength: f32,
}
impl Default for Visual {
    fn default() -> Self {
        Self {
            defeat_hue_shift: 0.,
            significant: 50,
            critical: 20,
            desaturation: 0.94,
            damage_red: 1.,
            recovery_red: 0.55,
            death_violet: 1.,
            death_violet_start: 0.45,
            death_ms: 1500,
            damage_ticks: 18,
            splat_opacity: 0.72,
            splat_reduced: 0.25,
            reduced_strength: 0.63,
        }
    }
}
impl Visual {
    pub fn grade(
        self,
        phase: Option<Phase>,
        hp: u8,
        maximum: u8,
        pulse: f32,
        death: Option<f32>,
        reduced: bool,
    ) -> [f32; 4] {
        let mild = if reduced { self.reduced_strength } else { 1. };
        let percent = |hp: u8| f32::from(hp) * 100. / f32::from(maximum.max(1));
        let desat = |hp| {
            ((f32::from(self.significant) - percent(hp))
                / f32::from(self.significant - self.critical))
            .clamp(0., 1.)
                * self.desaturation
        };
        match phase {
            None | Some(Phase::Full) => [0.; 4],
            Some(Phase::Waiting) => [desat(hp) * mild, pulse * self.damage_red * mild, 0., 0.],
            Some(Phase::Recovering {
                elapsed,
                duration,
                initial,
            }) => {
                let p = elapsed as f32 / duration as f32;
                let red = if percent(initial) <= f32::from(self.critical) {
                    (1. - (2. * p - 1.).abs()) * self.recovery_red
                } else {
                    0.
                };
                [desat(initial) * (1. - p) * mild, red * mild, 0., 0.]
            }
            Some(Phase::Dead) => {
                let p =
                    (death.unwrap_or_default() / (f32::from(self.death_ms) / 1000.)).clamp(0., 1.);
                [
                    (self.desaturation + p * (1. - self.desaturation)) * mild,
                    0.,
                    ((p - self.death_violet_start) / (1. - self.death_violet_start)).clamp(0., 1.)
                        * self.death_violet
                        * mild,
                    self.defeat_hue_shift,
                ]
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Config {
    pub visual: Visual,
    pub animations: [Animation; 4],
}
impl Config {
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut c = Self::default();
        settings::entries(text, |table, key, raw| {
            if table == "" && key == "schema_version" {
                return settings::schema(raw);
            }
            let n = |lo, hi| settings::integer(raw, lo, hi);
            let v = |lo, hi| settings::decimal(raw, lo, hi);
            if table == "damage" {
                let d = &mut c.visual;
                match key {
                    "significant_health_percent" => d.significant = n(1, 100)? as u8,
                    "critical_health_percent" => d.critical = n(0, 99)? as u8,
                    "desaturation" => d.desaturation = v(0., 1.)?,
                    "damage_red" => d.damage_red = v(0., 1.)?,
                    "recovery_red" => d.recovery_red = v(0., 1.)?,
                    "defeat_hue_shift" => d.defeat_hue_shift = v(-1., 1.)?,
                    "death_violet" => d.death_violet = v(0., 1.)?,
                    "death_violet_start" => d.death_violet_start = v(0., 0.99)?,
                    "death_ms" => d.death_ms = n(50, 10000)?,
                    "damage_ticks" => d.damage_ticks = n(1, 600)?,
                    "splat_opacity" => d.splat_opacity = v(0., 1.)?,
                    "splat_reduced" => d.splat_reduced = v(0., 1.)?,
                    "reduced_strength" => d.reduced_strength = v(0., 1.)?,
                    _ => return Err("parámetro visual desconocido".into()),
                }
            } else {
                let slot = match table {
                    "animation.sentinel" => 0,
                    "animation.stalker" => 1,
                    "animation.tank" => 2,
                    "animation.compiler" => 3,
                    _ => return Err("tabla desconocida".into()),
                };
                let a = &mut c.animations[slot];
                let boolean = || {
                    raw.parse::<bool>()
                        .map_err(|_| "se esperaba true o false".to_string())
                };
                match key {
                    "material" => {
                        a.use_atlas = match raw {
                            "\"industrial_atlas\"" => true,
                            "\"face_color\"" => false,
                            _ => return Err("unknown compatible material".into()),
                        }
                    }
                    key if key.starts_with("clip_") => {
                        let role = clip_index(&key[5..])?;
                        let name = raw
                            .strip_prefix('"')
                            .and_then(|s| s.strip_suffix('"'))
                            .ok_or("quoted clip name required")?;
                        let id = clip_index(name)?;
                        if (role == Clip::Dead as usize) != (id == Clip::Dead as usize) {
                            return Err("terminal and active clips cannot be interchanged".into());
                        }
                        a.clips[role] = Clip::ALL[id];
                    }
                    "scale" => a.scale = v(0.75, 1.25)?,
                    "playback" => a.playback = v(0.2, 3.)?,
                    "locomotion_cycles_per_tile" => a.locomotion = v(0.1, 8.)?,
                    "idle_ticks" => a.idle_ticks = n(1, 600)?,
                    "transition_ticks" => a.transition_ticks = n(1, 60)?,
                    "reaction_ticks" => a.reaction_ticks = n(1, 120)?,
                    "defeat_ticks" => a.defeat_ticks = n(1, 180)?,
                    "loop_idle" => a.loop_idle = boolean()?,
                    "loop_locomotion" => a.loop_locomotion = boolean()?,
                    _ => return Err("parámetro de animación desconocido".into()),
                }
            }
            Ok(())
        })?;
        if c.visual.critical >= c.visual.significant {
            return Err(
                "[damage]: critical_health_percent debe ser menor que significant_health_percent"
                    .into(),
            );
        }
        Ok(c)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_profile_ranges_and_effective_visuals() {
        let approved = Config::parse(include_str!("../../config/combat-identity.toml")).unwrap();
        assert_eq!(approved, Config::default());
        let b = Config::parse(
            "schema_version=1\n[damage]\ncritical_health_percent=30\n[animation.tank]\nplayback=2",
        )
        .unwrap();
        assert!(
            b.visual
                .grade(Some(Phase::Waiting), 25, 100, 0., None, false)[0]
                > approved
                    .visual
                    .grade(Some(Phase::Waiting), 25, 100, 0., None, false)[0]
        );
        assert_eq!(b.animations[2].playback, 2.);
        assert!(Config::parse("schema_version=1\n[animation.stalker]\nplayback=NaN").is_err());
        assert!(Config::parse("schema_version=1\n[damage]\ncritical_health_percent=60").is_err());
    }
}

#[cfg(test)]
mod compiler_config_tests {
    use super::*;
    #[test]
    fn compiler_visual_references_are_typed_and_change_effective_selection() {
        let a = include_str!("../../config/combat-identity.toml");
        let b = a
            .replace("clip_idle = \"idle\"", "clip_idle = \"hurt\"")
            .replace(
                "material = \"industrial_atlas\"",
                "material = \"face_color\"",
            )
            .replace("defeat_hue_shift = 0.0", "defeat_hue_shift = -0.5");
        let baseline = Config::parse(a).unwrap();
        let alternate = Config::parse(&b).unwrap();
        assert_eq!(baseline.animations[3].clip(Clip::Idle), Clip::Idle);
        assert_eq!(alternate.animations[3].clip(Clip::Idle), Clip::Hurt);
        assert!(!alternate.animations[3].use_atlas);
        assert_eq!(
            alternate
                .visual
                .grade(Some(Phase::Dead), 0, 100, 0., Some(1.5), false)[3],
            -0.5
        );
        assert_eq!(Config::parse(a).unwrap(), baseline);
        assert!(Config::parse(&b.replace("clip_idle = \"hurt\"", "clip_idle = \"dead\"")).is_err());
        assert!(
            Config::parse(&b.replace("clip_idle = \"hurt\"", "clip_idle = \"missing\"")).is_err()
        );
        assert!(
            Config::parse(&b.replace("material = \"face_color\"", "material = \"missing\""))
                .is_err()
        );
    }
}
