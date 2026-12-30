use super::{put, shade, span, Actor, Instant, Lens, NEAR};
use crate::viewmodel::volume::FACES;

#[derive(Clone, Copy, Default)]
pub(super) struct Pose {
    stride: f64,
    swing: f64,
    facing: Option<(f64, f64)>,
    brace: f64,
    recoil: f64,
    death: f64,
    kind: u8,
    strike: f64,
    amplified: bool,
}

impl Pose {
    pub(super) fn enhance(&mut self, actor: Actor, toward_player: (f64, f64)) {
        // BF marks attack only after dealing damage. Start with the strike pose.
        self.amplified = true;
        if actor.hp != 0 && actor.phase == 2 && actor.timer != 0 {
            self.strike = f64::from(actor.timer.min(10)) / 10.0;
            self.facing = Some(toward_player);
        }
    }
}

#[derive(Default)]
pub(super) struct Motion {
    key: Option<(u8, usize)>,
    sample: Option<((f64, f64), Instant)>,
    distance: f64,
    pose: Pose,
}

impl Motion {
    pub(super) fn observe(
        &mut self,
        level: u8,
        slot: usize,
        position: (f64, f64),
        actor: Actor,
        now: Instant,
    ) -> Pose {
        if self.key != Some((level, slot)) {
            *self = Self {
                key: Some((level, slot)),
                ..Self::default()
            };
        }
        if let Some((previous, stamp)) = self.sample {
            let elapsed = now.saturating_duration_since(stamp).as_secs_f64();
            let delta = (position.0 - previous.0, position.1 - previous.1);
            let distance = delta.0.hypot(delta.1);
            let fade = 1.0 - (-elapsed * 16.0).exp();
            if (1e-6..0.35).contains(&distance) {
                self.distance += distance;
                let direction = (delta.0 / distance, delta.1 / distance);
                let target = direction.1.atan2(direction.0);
                let old = self.pose.facing.map_or(target, |(x, y)| y.atan2(x));
                let delta = (target - old + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
                    - std::f64::consts::PI;
                let (y, x) = (old + delta * fade).sin_cos();
                self.pose.facing = Some((x, y));
            }
            let speed = if distance < 0.35 {
                (distance / elapsed.max(0.001) / 1.3).min(1.0)
            } else {
                0.0
            };
            self.pose.stride += (speed - self.pose.stride) * fade;
            let remaining = f64::from(actor.timer.min(10)) / 10.0;
            self.pose.brace +=
                (remaining * f64::from(u8::from(actor.phase == 2)) - self.pose.brace) * fade;
            self.pose.recoil +=
                (remaining * f64::from(u8::from(actor.phase == 3)) - self.pose.recoil) * fade;
            if actor.hp == 0 {
                self.pose.death = (self.pose.death + elapsed * 7.5).min(1.0);
            }
        }
        self.pose.kind = actor.kind;
        self.sample = Some((position, now));
        self.pose.swing = (self.distance * 23.0).sin() * self.pose.stride * (1.0 - self.pose.death);
        self.pose
    }
}

#[derive(Clone, Copy)]
struct Part {
    center: [f64; 3],
    half: [f64; 3],
    taper: f64,
    color: [u8; 3],
}

const ARMOR: [u8; 3] = [112, 76, 107];
const SUIT: [u8; 3] = [58, 49, 69];
const TRIM: [u8; 3] = [166, 104, 111];

fn body(pose: Pose, effects: bool) -> [Part; 19] {
    let part = |center, half, taper, color| Part {
        center,
        half,
        taper,
        color,
    };
    let swing = pose.swing * if pose.amplified { 0.083 } else { 0.047 };
    let thrust = (pose.brace * std::f64::consts::PI).sin() * 0.063 + pose.strike * 0.105;
    let recoil = pose.recoil * 0.042;
    let armor = match pose.kind {
        b'S' => [72, 115, 112],
        b'T' => [124, 104, 77],
        _ => ARMOR,
    };
    let glow = [
        190 + if effects {
            (pose.recoil * 32.0) as u8
        } else {
            0
        },
        113,
        77,
    ];
    [
        part([0.0, 0.340, 0.0], [0.120, 0.055, 0.076], 0.86, SUIT),
        part([0.0, 0.475, recoil], [0.132, 0.106, 0.080], 0.87, armor),
        part([0.0, 0.584, recoil], [0.047, 0.027, 0.044], 0.91, SUIT),
        part([0.0, 0.683, recoil], [0.079, 0.095, 0.072], 0.78, armor),
        part(
            [0.0, 0.686, -0.069 + recoil],
            [0.062, 0.013, 0.012],
            0.91,
            glow,
        ),
        part(
            [0.0, 0.647, -0.061 + recoil],
            [0.052, 0.030, 0.017],
            0.75,
            SUIT,
        ),
        part(
            [0.0, 0.503, -0.071 + recoil],
            [0.105, 0.072, 0.018],
            0.82,
            armor,
        ),
        part([-0.145, 0.556, recoil], [0.028, 0.037, 0.050], 0.74, armor),
        part([0.145, 0.556, recoil], [0.028, 0.037, 0.050], 0.74, armor),
        part(
            [-0.069, 0.155 + swing.abs() * 0.25, swing - 0.051],
            [0.041, 0.045, 0.018],
            0.76,
            armor,
        ),
        part(
            [0.069, 0.155 + swing.abs() * 0.25, -swing - 0.051],
            [0.041, 0.045, 0.018],
            0.76,
            armor,
        ),
        part([-0.143, 0.508, 0.0], [0.026, 0.065, 0.043], 0.72, TRIM),
        part([0.143, 0.508, 0.0], [0.026, 0.065, 0.043], 0.72, TRIM),
        part(
            [-0.141, 0.399 + thrust * 0.5, -thrust - swing * 0.2],
            [0.025, 0.058, 0.039],
            0.74,
            SUIT,
        ),
        part(
            [0.141, 0.399 + thrust * 0.5, -thrust + swing * 0.2],
            [0.025, 0.058, 0.039],
            0.74,
            SUIT,
        ),
        part(
            [-0.139, 0.335 + thrust, -thrust - swing * 0.2],
            [0.025, 0.024, 0.030],
            0.68,
            ARMOR,
        ),
        part(
            [0.139, 0.335 + thrust, -thrust + swing * 0.2],
            [0.025, 0.024, 0.030],
            0.68,
            ARMOR,
        ),
        part(
            [-0.069, 0.165 + swing.abs() * 0.25, swing],
            [0.053, 0.164 - swing.abs() * 0.25, 0.059],
            0.73,
            SUIT,
        ),
        part(
            [0.069, 0.165 + swing.abs() * 0.25, -swing],
            [0.053, 0.164 - swing.abs() * 0.25, 0.059],
            0.73,
            SUIT,
        ),
    ]
}

/// Reuse the historical animated body without changing actor collisions.
#[derive(Default)]
pub struct GpuActors {
    tracks: [Motion; 4],
    damage_until: [u64; 4],
    animation: [crate::enemy_rig::Track; 4],
    pub config: [crate::identity_config::Animation; 4],
    pub compiler_costs: Option<[std::time::Duration; 2]>,
}

impl GpuActors {
    pub fn observe_events(
        &mut self,
        state: &crate::native_world::LabSnapshot<'_>,
        events: &[crate::native_world::WorldEvent],
    ) {
        use crate::{native_core::Event, native_world::WorldEvent};
        for event in events {
            if let WorldEvent::Combat(Event::Damage { target, .. })
            | WorldEvent::BallisticDamage { target, .. } = event
            {
                if let Some(until) = self.damage_until.get_mut(target.0) {
                    if let Some(actor) = state.actors.get(target.0).copied().flatten() {
                        let slot = crate::enemy_config::Config::slot(actor.family);
                        *until = state.combat.tick + u64::from(self.config[slot].reaction_ticks);
                    }
                }
            }
        }
    }

    pub fn material_study(
        origin: [f32; 3],
        forward: [f32; 2],
        textured: bool,
        tick: u64,
        compiler_only: bool,
        config: [crate::identity_config::Animation; 4],
        mut emit: impl FnMut([[f32; 3]; 3], [f32; 3], Option<[[f32; 2]; 3]>),
    ) -> usize {
        for family in (if compiler_only { 3 } else { 0 })..4 {
            let (rest, _) = production_frames(family, 0).expect("validated AWE1");
            let rig = &crate::enemy_rig::rigs().expect("validated AWS1")[family];
            use crate::enemy_rig::Clip;
            let clips = [
                Clip::Idle,
                Clip::Patrol,
                Clip::Alert,
                Clip::Attack,
                Clip::Hurt,
                Clip::Dead,
            ];
            let settings = config[family];
            let time = (tick as f32 * settings.playback) as u64 + family as u64 * 13;
            let clip = settings.clip(clips[(time / 90 % clips.len() as u64) as usize]);
            let phase = (time % 90) as f32 / 89.;
            let palette = rig.palette((clip, phase), (clip, phase), 1.);
            std::hint::black_box(palette.hands);
            let lateral = if compiler_only {
                0.
            } else {
                (family as f32 - 1.5) * 0.57
            };
            let depth = if compiler_only {
                1.85
            } else {
                2.40 + (family % 2) as f32 * 0.24
            };
            let position = [
                origin[0] + forward[0] * depth - forward[1] * lateral,
                origin[1] + forward[1] * depth + forward[0] * lateral,
            ];
            let uv = textured.then(|| enemy_uv(family).expect("validated AWU1"));
            for (index, tri) in rest.chunks_exact(27).enumerate() {
                let points = std::array::from_fn(|i| {
                    let coordinate = |axis: usize| {
                        let j = i * 9 + axis * 2;
                        f32::from(i16::from_le_bytes([tri[j], tri[j + 1]])) / 1024.
                    };
                    let rest = [coordinate(0), coordinate(1), coordinate(2)];
                    let [x, y, z] = rig
                        .skin(&palette, index * 3 + i, rest)
                        .map(|v| v * settings.scale);
                    [
                        position[0] + forward[0] * y + forward[1] * x,
                        position[1] + forward[1] * y - forward[0] * x,
                        z.max(0.),
                    ]
                });
                emit(
                    points,
                    std::array::from_fn(|i| f32::from(tri[6 + i]) / 255.),
                    uv.map(|uv| triangle_uv(uv, index)),
                );
            }
        }
        if compiler_only {
            1
        } else {
            4
        }
    }

    pub fn triangles(
        &mut self,
        state: &crate::native_world::LabSnapshot<'_>,
        now: Instant,
        effects: bool,
        production: bool,
        textured: bool,
        mut emit: impl FnMut([[f32; 3]; 3], [f32; 3], Option<[[f32; 2]; 3]>),
    ) -> usize {
        use crate::native_map::Family;
        let unit = f64::from(crate::spatial::TILE);
        let mut visible = 0;
        for actor in state.actors.iter().flatten() {
            let slot = actor.id.0;
            let position = (
                f64::from(actor.body.center.x) / unit,
                f64::from(actor.body.center.y) / unit,
            );
            let player = state.player.position;
            let toward = (
                f64::from(player.x) / unit - position.0,
                f64::from(player.y) / unit - position.1,
            );
            let length = toward.0.hypot(toward.1).max(0.001);
            let forward = (toward.0 / length, toward.1 / length);
            let (kind, width, height) = match actor.family {
                Family::Sentry => (b'E', 1., 1.),
                Family::Stalker => (b'S', 0.84, 1.07),
                Family::Tank => (b'T', 1.32, 1.09),
                Family::Boss => (b'B', 1.52, 1.16),
            };
            let wounded = self.damage_until[slot]
                .saturating_sub(state.combat.tick)
                .min(10) as u8;
            let visual = Actor {
                kind,
                hp: actor.health,
                phase: if wounded > 0 {
                    3
                } else if actor.attack_ticks > 0 {
                    2
                } else {
                    0
                },
                timer: wounded.max(actor.attack_ticks),
                ..Actor::default()
            };
            let mut pose = self.tracks[slot].observe(0, slot, position, visual, now);
            pose.enhance(visual, forward);
            if actor.family == Family::Boss && actor.visual_intent == 2 {
                pose.facing = Some(forward);
            }
            if !production && pose.death >= 1. {
                continue;
            }
            visible += 1;
            let (fx, fy) = pose.facing.unwrap_or(forward);
            if production {
                let family = match actor.family {
                    Family::Sentry => 0,
                    Family::Stalker => 1,
                    Family::Tank => 2,
                    Family::Boss => 3,
                };
                use crate::enemy_rig::Clip;
                let rig = &crate::enemy_rig::rigs().expect("validated AWS1")[family];
                let clip = if actor.health == 0 {
                    Clip::Dead
                } else if actor.attack_ticks > 0 {
                    Clip::Attack
                } else if wounded > 0 {
                    Clip::Hurt
                } else if actor.visual_intent == 1 {
                    Clip::Alert
                } else if actor.visual_intent == 3 {
                    Clip::Search
                } else if pose.stride > 0.05 && actor.visual_intent == 2 {
                    Clip::Chase
                } else if pose.stride > 0.05 && family == 0 {
                    Clip::Patrol
                } else if pose.stride > 0.05 {
                    Clip::Move
                } else {
                    Clip::Idle
                };
                let settings = self.config[family];
                let rig_start = (actor.family == Family::Boss).then(Instant::now);
                let palette = self.animation[slot].evaluate(
                    settings.clip(clip),
                    state.combat.tick,
                    self.tracks[slot].distance as f32,
                    rig,
                    settings,
                );
                let rig_elapsed = rig_start.map(|start| start.elapsed());
                let skin_start = rig_elapsed.map(|_| Instant::now());
                let (rest, _) = production_frames(family, 0).expect("validated AWE1");
                let uv = (textured && settings.use_atlas)
                    .then(|| enemy_uv(family).expect("validated AWU1"));
                for (index, tri) in rest.chunks_exact(27).enumerate() {
                    let points = std::array::from_fn(|i| {
                        let coordinate = |axis: usize| {
                            let offset = i * 9 + axis * 2;
                            f32::from(i16::from_le_bytes([tri[offset], tri[offset + 1]])) / 1024.
                        };
                        let [x, y, z] = rig
                            .skin(
                                &palette,
                                index * 3 + i,
                                [coordinate(0), coordinate(1), coordinate(2)],
                            )
                            .map(|v| v * settings.scale);
                        [
                            (position.0 - fx * f64::from(y) - fy * f64::from(x)) as f32,
                            (position.1 - fy * f64::from(y) + fx * f64::from(x)) as f32,
                            z.max(0.),
                        ]
                    });
                    emit(
                        points,
                        std::array::from_fn(|i| f32::from(tri[6 + i]) / 255.),
                        uv.map(|u| triangle_uv(u, index)),
                    );
                }
                if let (Some(rig), Some(skin)) = (rig_elapsed, skin_start) {
                    self.compiler_costs = Some([rig, skin.elapsed()]);
                }
                continue;
            }
            for part in body(pose, effects) {
                let corners: [[f32; 3]; 8] = std::array::from_fn(|i| {
                    let sign = |a| {
                        if i & (1_usize << a) != 0_usize {
                            1.
                        } else {
                            -1.
                        }
                    };
                    let taper = if i & 2 == 0 { 1. } else { part.taper };
                    let x = (part.center[0] + part.half[0] * sign(0) * taper) * width;
                    let z = (part.center[2] + part.half[2] * sign(2) * taper) * width;
                    let y = (part.center[1] + part.half[1] * sign(1))
                        * height
                        * (1. - 0.84 * pose.death);
                    [
                        (position.0 - fx * z - fy * x) as f32,
                        (position.1 - fy * z + fx * x) as f32,
                        y as f32,
                    ]
                });
                for ([a, b, c, d], shade) in FACES
                    .into_iter()
                    .zip([0.83_f32, 1.13, 0.64, 1.08, 0.73, 0.92])
                {
                    let color = part
                        .color
                        .map(|channel| (f32::from(channel) * shade / 255.).min(1.));
                    emit([corners[a], corners[b], corners[c]], color, None);
                    emit([corners[a], corners[c], corners[d]], color, None);
                }
            }
        }
        visible
    }
}

fn production_frames(family: usize, frame: usize) -> Option<(&'static [u8], &'static [u8])> {
    let mut bytes = include_bytes!("../assets/gpu/combat-identity.awe").strip_prefix(b"AWE1")?;
    let mut rest = &[][..];
    for index in 0..family * 5 + frame + 1 {
        let count = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
        let length = count.checked_mul(9)?;
        let data = bytes.get(4..4 + length)?;
        if index == family * 5 {
            rest = data;
        }
        if index == family * 5 + frame && data.len() == rest.len() && count % 3 == 0 {
            return Some((rest, data));
        }
        bytes = bytes.get(4 + length..)?;
    }
    None
}

pub const ENEMY_ATLAS: &[u8] = include_bytes!("../assets/gpu/enemy-materials.rgba");
pub const ENEMY_MIPS: [u32; 4] = [512, 256, 128, 64];
const ENEMY_UV: &[u8] = include_bytes!("../assets/gpu/enemy-materials.awu");

fn next_family(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let count = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
    let payload = bytes.get(4..)?;
    let length = count.checked_mul(4)?;
    Some((payload.get(..length)?, payload.get(length..)?))
}

fn enemy_uv(family: usize) -> Option<&'static [u8]> {
    let mut bytes = ENEMY_UV.strip_prefix(b"AWU1")?;
    for _ in 0..family {
        bytes = next_family(bytes)?.1;
    }
    Some(next_family(bytes)?.0)
}

fn triangle_uv(data: &[u8], triangle: usize) -> [[f32; 2]; 3] {
    std::array::from_fn(|i| {
        std::array::from_fn(|axis| {
            let offset = 12 * triangle + 4 * i + 2 * axis;
            f32::from(u16::from_le_bytes([data[offset], data[offset + 1]])) / 65535.
        })
    })
}

pub fn validate_enemy_rigs() -> Result<(), &'static str> {
    let rigs = crate::enemy_rig::rigs()?;
    for (family, rig) in rigs.iter().enumerate() {
        let (rest, _) = production_frames(family, 0).ok_or("AWE1: malla ausente")?;
        if rest.len() / 9 != rig.vertices() {
            return Err("AWS1: influencias incompatibles con AWE1");
        }
    }
    Ok(())
}

pub fn validate_enemy_materials() -> Result<(), &'static str> {
    validate_enemy_assets(ENEMY_UV, ENEMY_ATLAS)
}

fn validate_enemy_assets(uv: &[u8], atlas: &[u8]) -> Result<(), &'static str> {
    let byte_count = 8 * ENEMY_MIPS
        .iter()
        .map(|&edge| (edge * edge) as usize)
        .sum::<usize>();
    if atlas.len() != byte_count {
        return Err("Atlas MS-01: longitud o mipmaps inválidos");
    }
    let mut remaining = uv
        .strip_prefix(b"AWU1")
        .ok_or("UV MS-01: versión inválida")?;
    for family in 0..4 {
        let (coords, tail) =
            next_family(remaining).ok_or("UV MS-01: bloque de familia truncado")?;
        let (rest, _) = production_frames(family, 0).ok_or("AWE1: familia ausente")?;
        if (1..5).any(|frame| production_frames(family, frame).is_none()) {
            return Err("AWE1: falta una pose compatible con el atlas MS-01");
        }
        if coords.len() / 4 != rest.len() / 9 {
            return Err("UV MS-01: la geometría AWE1 no corresponde");
        }
        if coords.chunks_exact(2).any(|v| {
            let pixel = u32::from(u16::from_le_bytes([v[0], v[1]])) * 512 / 65535;
            !(12..116).contains(&(pixel % 128))
        }) {
            return Err("UV MS-01: coordenada fuera de la zona útil del atlas");
        }
        remaining = tail;
    }
    if !remaining.is_empty() {
        return Err("UV MS-01: datos extra al final");
    }
    Ok(())
}

type Vertex = [f64; 3];

fn edge(a: Vertex, b: Vertex, x: f64, y: f64) -> f64 {
    (x - a[0]) * (b[1] - a[1]) - (y - a[1]) * (b[0] - a[0])
}

struct Raster<'a> {
    depths: &'a mut [f32],
    walls: &'a [f64],
    rgb: &'a mut [u8],
    lens: Lens,
    bounds: (usize, usize, usize, usize),
}

impl Raster<'_> {
    fn triangle(&mut self, [a, b, c]: [Vertex; 3], color: [u8; 3]) {
        let area = edge(a, b, c[0], c[1]);
        // Indexed convex pieces use consistent winding in screen space.
        if area <= 1e-6 {
            return;
        }
        let inv_area = area.recip();
        let (left, top, right, bottom) = self.bounds;
        let xs = span(a[0].min(b[0]).min(c[0]), a[0].max(b[0]).max(c[0]), right);
        let ys = span(a[1].min(b[1]).min(c[1]), a[1].max(b[1]).max(c[1]), bottom);
        let width = self.lens.size.0;
        for y in ys.start.max(top)..ys.end {
            for x in xs.start.max(left)..xs.end {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w = [
                    edge(b, c, px, py) * inv_area,
                    edge(c, a, px, py) * inv_area,
                    edge(a, b, px, py) * inv_area,
                ];
                if w.iter().any(|&weight| weight < 0.0) {
                    continue;
                }
                let inverse = w[0] * a[2] + w[1] * b[2] + w[2] * c[2];
                let index = y * width + x;
                if inverse as f32 > self.depths[index]
                    && inverse > self.walls[x * self.lens.rays / width].recip()
                {
                    self.depths[index] = inverse as f32;
                    let grain = (((w[1] * 8.0) as u8 ^ (w[2] * 8.0) as u8) & 1) * 7;
                    put(
                        self.rgb,
                        width,
                        x,
                        y,
                        color.map(|channel| channel.saturating_sub(grain)),
                    );
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    depths: &mut [f32],
    walls: &[f64],
    rgb: &mut [u8],
    lens: Lens,
    horizon: f64,
    eye: f64,
    (side, depth): (f64, f64),
    pose: Pose,
    effects: bool,
    (fx, fy): (f64, f64),
) {
    let (width, height) = lens.size;
    let (sin, cos) = pose
        .facing
        .map(|(dx, dy)| {
            let yaw = (dy * fx - dx * fy).atan2(-(dx * fx + dy * fy));
            yaw.sin_cos()
        })
        .unwrap_or((0.0, 1.0));
    let project = |x: f64, y: f64, z: f64| {
        let scale = lens.focal / z;
        [
            width as f64 * 0.5 + x * scale,
            horizon + (eye - y) * scale,
            z.recip(),
        ]
    };
    let frame = [depth - 0.24, depth + 0.24].into_iter().flat_map(|z| {
        [side - 0.24, side + 0.24]
            .into_iter()
            .flat_map(move |x| [0.0, 0.81].into_iter().map(move |y| project(x, y, z)))
    });
    let (mut left, mut top, mut right, mut bottom) = (width, height - 12, 0, 0);
    for [x, y, _] in frame {
        left = left.min(x.floor().clamp(0.0, width as f64) as usize);
        top = top.min(y.floor().clamp(0.0, (height - 12) as f64) as usize);
        right = right.max(x.ceil().clamp(0.0, width as f64) as usize);
        bottom = bottom.max(y.ceil().clamp(0.0, (height - 12) as f64) as usize);
    }
    if left >= right || top >= bottom {
        return;
    }
    let mut raster = Raster {
        depths,
        walls,
        rgb,
        lens,
        bounds: (left, top, right, bottom),
    };
    for part in body(pose, effects) {
        let vertices: [Vertex; 8] = std::array::from_fn(|index| {
            let sign = |axis: usize| {
                if index & (1usize << axis) == 0usize {
                    -1.0
                } else {
                    1.0
                }
            };
            let taper = if index & 2 == 0 { 1.0 } else { part.taper };
            let x = part.center[0] + part.half[0] * sign(0) * taper;
            let y = (part.center[1] + part.half[1] * sign(1)) * (1.0 - 0.84 * pose.death);
            let z = part.center[2] + part.half[2] * sign(2) * taper;
            project(side + x * cos + z * sin, y, depth + z * cos - x * sin)
        });
        if vertices.iter().any(|v| v[2] >= NEAR.recip()) {
            continue;
        }
        for ([a, b, c, d], tint) in FACES.into_iter().zip([0.83, 1.13, 0.64, 1.08, 0.73, 0.92]) {
            let color = shade(
                part.color
                    .map(|channel| (f64::from(channel) * tint).min(255.0) as u8),
                depth,
            );
            raster.triangle([vertices[a], vertices[b], vertices[c]], color);
            raster.triangle([vertices[a], vertices[c], vertices[d]], color);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn ms01_assets_validate_every_family_and_reject_corruption() {
        super::validate_enemy_materials().unwrap();
        assert!(super::validate_enemy_assets(&super::ENEMY_UV[1..], super::ENEMY_ATLAS).is_err());
        assert!(super::validate_enemy_assets(super::ENEMY_UV, &super::ENEMY_ATLAS[..4]).is_err());
        let mut corrupt = super::ENEMY_UV.to_vec();
        corrupt[8..10].copy_from_slice(&0_u16.to_le_bytes());
        assert!(super::validate_enemy_assets(&corrupt, super::ENEMY_ATLAS).is_err());
        let mut color_triangles = 0;
        let mut textured_triangles = 0;
        super::GpuActors::material_study(
            [2.5, 7.5, 0.75],
            [1., 0.],
            false,
            0,
            false,
            Default::default(),
            |_, _, uv| {
                assert!(uv.is_none());
                color_triangles += 1;
            },
        );
        let count = super::GpuActors::material_study(
            [2.5, 7.5, 0.75],
            [1., 0.],
            true,
            0,
            false,
            Default::default(),
            |_, _, uv| {
                let tex = uv.unwrap();
                let tile = tex[0].map(|s| (s * 4.) as u8);
                assert!(tex.into_iter().all(|p| p.map(|s| (s * 4.) as u8) == tile));
                textured_triangles += 1;
            },
        );
        assert_eq!(count, 4);
        assert_eq!(color_triangles, textured_triangles);
        assert_eq!(textured_triangles, 912 + 924 + 936 + 1024);
    }

    #[test]
    fn production_enemy_frames_are_bounded_and_animated() {
        let mut total = 0;
        for family in 0..4 {
            let (rest, attack) = super::production_frames(family, 3).unwrap();
            assert_eq!(rest.len() % 27, 0);
            assert_ne!(rest, attack);
            assert!(rest.len() > 1000);
            total += rest.len() / 9;
        }
        assert!(total < 16000);
    }

    use super::*;

    /// Runs without the game map, VM or SDL. Use --ignored --nocapture in an optimized test build.
    #[test]
    #[ignore = "manual synthetic raster benchmark"]
    fn diagnostic_actor_density() {
        let lens = Lens::new((960, 540), 960, 90.0).unwrap();
        let mut walls = vec![f64::INFINITY; 960];
        walls[410..480].fill(0.75);
        let mut depths = vec![0.0; 960 * 528];
        let mut rgb = vec![0; 960 * 540 * 3];
        let states = [
            ("standing", Pose::default()),
            (
                "attack",
                Pose {
                    brace: 0.8,
                    ..Pose::default()
                },
            ),
            (
                "hurt",
                Pose {
                    recoil: 0.75,
                    ..Pose::default()
                },
            ),
            (
                "fall",
                Pose {
                    death: 0.58,
                    ..Pose::default()
                },
            ),
        ];
        for actors in [1, 2, 3, 4, 8] {
            let mut samples = Vec::with_capacity(240);
            for frame in 0..260 {
                let started = Instant::now();
                depths.fill(0.0);
                for actor in 0..actors {
                    let mut pose = states[(frame / 15 + actor) % states.len()].1;
                    pose.kind = b"EST"[actor % 3];
                    pose.facing = Some((0.85, if actor % 2 == 0 { 0.53 } else { -0.53 }));
                    pose.swing = (f64::from(frame as u16) * 0.12).sin() * 0.07;
                    draw(
                        &mut depths,
                        &walls,
                        &mut rgb,
                        lens,
                        264.0,
                        0.75,
                        (0.11 * actor as f64 - 0.19, 1.12 + 0.31 * actor as f64),
                        pose,
                        true,
                        (1.0, 0.0),
                    );
                }
                if frame >= 20 {
                    samples.push(started.elapsed().as_nanos());
                }
                std::hint::black_box(&rgb);
            }
            samples.sort_unstable();
            println!(
                "actors={actors} p50_ns={} p95_ns={} p99_ns={} max_ns={}",
                samples[119], samples[227], samples[237], samples[239]
            );
        }
        if let Some(directory) = std::env::var_os("BFENGINE_HOSTILITY_DIAGNOSTIC_CAPTURE") {
            for (name, pose) in states {
                rgb.fill(20);
                depths.fill(0.0);
                draw(
                    &mut depths,
                    &walls,
                    &mut rgb,
                    lens,
                    264.0,
                    0.75,
                    (-0.15, 1.12),
                    pose,
                    true,
                    (1.0, 0.0),
                );
                draw(
                    &mut depths,
                    &walls,
                    &mut rgb,
                    lens,
                    264.0,
                    0.75,
                    (0.2, 2.6),
                    Pose {
                        kind: b'T',
                        facing: Some((0.8, 0.6)),
                        ..pose
                    },
                    true,
                    (1.0, 0.0),
                );
                let mut image = b"P6\n960 540\n255\n".to_vec();
                image.extend_from_slice(&rgb);
                std::fs::write(
                    std::path::Path::new(&directory).join(format!("{name}.ppm")),
                    image,
                )
                .unwrap();
            }
        }
    }

    #[test]
    fn four_bodies_share_depth_regardless_of_draw_order() {
        let size = (320, 200);
        let lens = Lens::new(size, 320, 90.0).unwrap();
        let walls = vec![f64::INFINITY; 320];
        let instances = [
            ((-0.07, 1.80), b'E'),
            ((0.06, 2.32), b'S'),
            ((0.11, 2.95), b'T'),
            ((-0.14, 3.47), b'E'),
        ];
        let render = |reverse| {
            let mut depth = vec![0.0; 320 * 188];
            let mut rgb = vec![0; 320 * 200 * 3];
            for index in 0..instances.len() {
                let (position, kind) = instances[if reverse { 3 - index } else { index }];
                draw(
                    &mut depth,
                    &walls,
                    &mut rgb,
                    lens,
                    94.0,
                    0.75,
                    position,
                    Pose {
                        kind,
                        ..Pose::default()
                    },
                    false,
                    (1.0, 0.0),
                );
            }
            (depth, rgb)
        };
        let front = render(false);
        assert!(front.0.iter().any(|&sample| sample > 0.0));
        assert_eq!(front, render(true));
    }

    #[test]
    fn a_near_column_blocks_only_the_overlapping_part() {
        let lens = Lens::new((320, 200), 320, 90.0).unwrap();
        let mut depths = vec![0.0; 320 * 188];
        let mut rgb = vec![0; 320 * 200 * 3];
        let mut wall = vec![f64::INFINITY; 320];
        wall[..160].fill(0.7);
        draw(
            &mut depths,
            &wall,
            &mut rgb,
            lens,
            94.0,
            0.75,
            (0.0, 1.5),
            Pose {
                brace: 0.5,
                recoil: 0.7,
                ..Pose::default()
            },
            true,
            (1.0, 0.0),
        );
        assert!(depths
            .chunks_exact(320)
            .all(|row| row[..160].iter().all(|&z| z == 0.0)));
        assert!(depths
            .chunks_exact(320)
            .any(|row| row[160..].iter().any(|&z| z > 0.0)));
    }

    #[test]
    fn motion_turns_with_travel_settles_and_resets_on_level_change() {
        let mut motion = Motion::default();
        let start = Instant::now();
        let mut actor = Actor {
            hp: 5,
            ..Actor::default()
        };
        motion.observe(1, 0, (1.0, 1.0), actor, start);
        let stamp = |ms| start + std::time::Duration::from_millis(ms);
        let moving = motion.observe(1, 0, (1.08, 1.0), actor, stamp(60));
        assert!(moving.stride > 0.2 && moving.swing.abs() > 0.01);
        assert_eq!(moving.facing, Some((1.0, 0.0)));
        let idle = motion.observe(1, 0, (1.08, 1.0), actor, stamp(480));
        assert!(idle.stride < 0.01);
        actor.hp = 0;
        assert!(motion.observe(1, 0, (1.08, 1.0), actor, stamp(650)).death > 0.5);
        actor.hp = 5;
        assert_eq!(
            motion.observe(2, 0, (1.08, 1.0), actor, stamp(700)).death,
            0.0
        );
    }

    #[test]
    fn body_is_grounded_and_occluded_by_nearer_wall() {
        let lens = Lens::new((320, 200), 320, 90.0).unwrap();
        let mut depths = vec![0.0; 320 * 188];
        let mut rgb = vec![0; 320 * 200 * 3];
        let mut walls = vec![1.0; 320];
        draw(
            &mut depths,
            &walls,
            &mut rgb,
            lens,
            94.0,
            0.75,
            (0.0, 3.0),
            Pose::default(),
            true,
            (1.0, 0.0),
        );
        assert!(rgb.iter().all(|&v| v == 0));
        walls.fill(f64::INFINITY);
        draw(
            &mut depths,
            &walls,
            &mut rgb,
            lens,
            94.0,
            0.75,
            (0.0, 3.0),
            Pose::default(),
            true,
            (1.0, 0.0),
        );
        assert!(rgb.iter().any(|&v| v != 0));
        assert!(rgb[188 * 320 * 3..].iter().all(|&v| v == 0));
        for part in body(Pose::default(), true) {
            assert!(part.center[1] >= part.half[1] && part.center[1] + part.half[1] <= 0.78);
        }
    }
}
