//! Bounded, presentation-only effects for the experimental GPU profile.
use crate::{
    native_map::{Map, Tile},
    spatial::{self, TILE},
};
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Impact {
    pub position: [i32; 3],
    pub axis: usize,
    pub sign: i32,
    pub material: Tile,
    pub tile: [i32; 2],
}

pub(crate) fn contact(map: &Map, start: [i32; 3], end: [i32; 3]) -> Option<Impact> {
    let (width, height) = map.dimensions();
    let unit = i64::from(TILE);
    let mut nearest = None;
    for y in 0..height as i32 {
        for x in 0..width as i32 {
            let material = map.tile(x, y);
            let Some(height) = crate::native::surface_height(material.material()) else {
                continue;
            };
            let bounds = [
                (i64::from(x) * unit, i64::from(x + 1) * unit),
                (i64::from(y) * unit, i64::from(y + 1) * unit),
                (0, (height * f64::from(TILE)).round() as i64),
            ];
            let Some(entry) = spatial::segment_entry(start, end, bounds) else {
                continue;
            };
            if nearest
                .as_ref()
                .is_some_and(|(old, _)| !entry.cmp(*old).is_lt())
            {
                continue;
            }
            let position = entry.point(start, end);
            let face = (0..3)
                .filter(|&axis| start[axis] != end[axis])
                .min_by_key(|&axis| {
                    let boundary = if end[axis] > start[axis] {
                        bounds[axis].0
                    } else {
                        bounds[axis].1
                    };
                    (boundary - i64::from(position[axis])).abs()
                })?;
            nearest = Some((
                entry,
                Impact {
                    position,
                    axis: face,
                    sign: if end[face] > start[face] { -1 } else { 1 },
                    material,
                    tile: [x, y],
                },
            ));
        }
    }
    nearest.map(|(_, impact)| impact)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub particles: usize,
    pub marks: usize,
    pub persistence: u16,
    pub intensity: u8,
    pub shadow: u8,
    pub ambient: u8,
    pub reduced: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            particles: 96,
            marks: 24,
            persistence: 300,
            intensity: 75,
            shadow: 1,
            ambient: 100,
            reduced: false,
        }
    }
}
impl Config {
    pub fn load(path: Option<&Path>) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let Some(path) = path else {
            return Ok(Self::default());
        };
        Ok(Self::parse(&std::fs::read_to_string(path)?)?)
    }
    fn parse(text: &str) -> Result<Self, String> {
        let mut c = Self::default();
        let mut keys = std::collections::BTreeSet::new();
        let mut enabled = true;
        for (line_no, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let invalid = || format!("Configuración gráfica inválida en línea {}", line_no + 1);
            let (key, value) = line.split_once('=').ok_or_else(invalid)?;
            let (key, value) = (key.trim(), value.trim());
            if !keys.insert(key) {
                return Err(invalid());
            }
            let integer = |lo, hi| {
                value
                    .parse::<u16>()
                    .ok()
                    .filter(|v| (lo..=hi).contains(v))
                    .ok_or_else(invalid)
            };
            match key {
                "version" => {
                    integer(1, 1)?;
                }
                "particles_enabled" => enabled = value.parse().map_err(|_| invalid())?,
                "max_particles" => c.particles = usize::from(integer(0, 192)?),
                "max_decals" => c.marks = usize::from(integer(0, 48)?),
                "decal_ticks" => c.persistence = integer(1, 1200)?,
                "intensity_percent" => c.intensity = integer(0, 100)? as u8,
                "shadow_quality" => c.shadow = integer(0, 1)? as u8,
                "ambient_percent" => c.ambient = integer(70, 115)? as u8,
                "reduced_effects" => c.reduced = value.parse().map_err(|_| invalid())?,
                "atlas_size" => {
                    integer(512, 512)?;
                }
                _ => return Err(invalid()),
            }
        }
        if !keys.contains("version") {
            return Err("Falta version = 1".into());
        }
        if !enabled {
            c.particles = 0;
        }
        Ok(c)
    }
}

#[derive(Clone, Copy)]
pub struct Element {
    pub position: [f32; 3],
    pub axis: usize,
    pub size: f32,
    pub color: [f32; 3],
    pub alpha: f32,
}
struct Item {
    visual: Element,
    velocity: [f32; 3],
    remaining: u16,
    duration: u16,
    door: Option<[i32; 2]>,
}

pub struct Effects {
    pub config: Config,
    particles: Vec<Item>,
    marks: Vec<Item>,
    cursor: usize,
    random: u32,
    pub contacts: u64,
    pub peak_particles: usize,
    pub peak_marks: usize,
}
impl Effects {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            particles: Vec::with_capacity(config.particles),
            marks: Vec::with_capacity(config.marks),
            cursor: 0,
            random: 751,
            contacts: 0,
            peak_particles: 0,
            peak_marks: 0,
        }
    }
    pub fn tick(&mut self) {
        for p in &mut self.particles {
            p.remaining -= 1;
            for (position, speed) in p.visual.position.iter_mut().zip(p.velocity) {
                *position += speed;
            }
            p.velocity[2] -= 0.0015;
            if p.visual.position[2] < 0.02 {
                p.remaining = 0;
            }
        }
        for d in &mut self.marks {
            d.remaining -= 1;
        }
        self.particles.retain(|p| p.remaining != 0);
        self.marks.retain(|p| p.remaining != 0);
    }
    pub fn door_opened(&mut self, x: i32, y: i32) {
        self.marks.retain(|item| item.door != Some([x, y]));
    }

    pub fn emit(&mut self, impact: Impact) {
        self.contacts += 1;
        let reduced = self.config.reduced;
        let intensity = f32::from(self.config.intensity) / 100.;
        if intensity == 0. {
            return;
        }
        let position = impact.position.map(|v| v as f32 / TILE as f32);
        let metal = matches!(impact.material, Tile::Door | Tile::Exit);
        if self.config.marks > 0 && !reduced {
            let mut mark = position;
            mark[impact.axis] += impact.sign as f32 * 0.008;
            let duration = self.config.persistence;
            let item = Item {
                visual: Element {
                    position: mark,
                    axis: impact.axis,
                    size: 0.046,
                    color: if metal {
                        [0.07, 0.073, 0.08]
                    } else {
                        [0.09, 0.076, 0.06]
                    },
                    alpha: 0.75 * intensity,
                },
                velocity: [0.; 3],
                remaining: duration,
                duration,
                door: (impact.material == Tile::Door).then_some(impact.tile),
            };
            if self.marks.len() < self.config.marks {
                self.marks.push(item);
            } else {
                self.marks[self.cursor] = item;
                self.cursor = (self.cursor + 1) % self.config.marks;
            }
            self.peak_marks = self.peak_marks.max(self.marks.len());
        }
        for i in 0..(if reduced { 3 } else { 12 }).min(self.config.particles - self.particles.len())
        {
            let mut velocity = std::array::from_fn(|_| {
                self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
                ((self.random >> 24) as f32 / 255. - 0.5) * 0.046
            });
            velocity[impact.axis] = impact.sign as f32 * (0.011 + velocity[impact.axis].abs());
            let mut p = position;
            p[impact.axis] += impact.sign as f32 * 0.018;
            let duration = if metal { 14 } else { 20 };
            self.particles.push(Item {
                visual: Element {
                    position: p,
                    axis: 3,
                    size: if metal { 0.026 } else { 0.042 },
                    color: if metal {
                        [0.97, 0.61, 0.23]
                    } else if i % 3 == 0 {
                        [0.49, 0.39, 0.29]
                    } else {
                        [0.37, 0.33, 0.29]
                    },
                    alpha: intensity * (if reduced { 0.55 } else { 1. }),
                },
                velocity,
                remaining: duration,
                duration,
                door: None,
            });
        }
        self.peak_particles = self.peak_particles.max(self.particles.len());
    }
    pub fn elements(&self) -> impl Iterator<Item = Element> + '_ {
        self.marks.iter().chain(&self.particles).map(|p| {
            let life = f32::from(p.remaining) / f32::from(p.duration);
            Element {
                alpha: p.visual.alpha
                    * if p.visual.axis == 3 {
                        life
                    } else {
                        (life * 4.).min(1.)
                    },
                ..p.visual
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combat_vfx_validates_configuration_and_bounds_lifetime() {
        let config =
            Config::parse("version=1\nmax_particles=7\nmax_decals=2\ndecal_ticks=24").unwrap();
        assert!(Config::parse("version=1\nmax_particles=193").is_err());
        assert!(Config::parse("version=1\nversion=1").is_err());
        assert!(Config::parse("version=1\natlas_size=1024").is_err());
        let mut fx = Effects::new(config);
        assert_eq!(fx.elements().count(), 0);
        for _ in 0..50 {
            fx.emit(Impact {
                position: [256, 256, 128],
                axis: 0,
                sign: 1,
                material: Tile::Door,
                tile: [1, 1],
            });
        }
        assert_eq!((fx.peak_particles, fx.peak_marks), (7, 2));
        assert!(fx.elements().any(|e| e.color[0] > 0.9));
        for _ in 0..24 {
            fx.tick();
        }
        assert_eq!(fx.elements().count(), 0);
    }

    #[test]
    fn combat_vfx_observes_surfaces_without_changing_simulation() {
        use crate::native_world::{Lab, TickInput, WorldEvent};
        let mut reference = Lab::gunplay().unwrap();
        let mut preview = Lab::gunplay().unwrap();
        preview.enable_surface_feedback();
        let mut hits = 0;
        for tick in 0..40 {
            let mut input = TickInput::default();
            input.combat.fire = tick == 1;
            let mut expected = Vec::new();
            reference.step(input, |e| expected.push(e));
            let mut observed = Vec::new();
            preview.step(input, |e| match e {
                WorldEvent::SurfaceImpact(_) => hits += 1,
                _ => observed.push(e),
            });
            assert_eq!(expected, observed);
            assert_eq!(preview.player(), reference.player());
            assert_eq!(preview.combat().snapshot(), reference.combat().snapshot());
        }
        assert_eq!(hits, 1);
    }
}
