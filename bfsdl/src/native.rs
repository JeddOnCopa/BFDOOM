//! Native DDA and rasterization. No mutable access to the gameplay tape.

use crate::{
    bridge::{Actor, MAX_ACTORS, World},
    hybrid::{self, Options, put},
    materials,
};
use std::time::{Duration, Instant};

const NEAR: f64 = 0.125;
const WALL_HEIGHT: f64 = 1.23;
const DOOR_HEIGHT: f64 = 0.94;

pub fn step_fov(current: f64, wider: bool) -> f64 {
    const PRESETS: [f64; 4] = [75.0, 90.0, 100.0, 110.0];
    if wider {
        PRESETS
            .into_iter()
            .find(|value| *value > current)
            .unwrap_or(current)
    } else {
        PRESETS
            .into_iter()
            .rev()
            .find(|value| *value < current)
            .unwrap_or(current)
    }
}

#[derive(Clone, Copy)]
pub struct Lens {
    size: (usize, usize),
    rays: usize,
    focal: f64,
}

impl Lens {
    pub fn new(size: (usize, usize), rays: usize, fov: f64) -> Result<Self, &'static str> {
        if !(160..=1280).contains(&size.0)
            || !(100..=720).contains(&size.1)
            || !(1..=size.0).contains(&rays)
            || !(60.0..=110.0).contains(&fov)
        {
            return Err(
                "Native requires a 60–110 degree horizontal FOV and valid viewport/ray count",
            );
        }
        Ok(Self {
            size,
            rays,
            focal: size.0 as f64 / (2.0 * (fov.to_radians() / 2.0).tan()),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub depth: f64,
    pub material: u8,
    pub u: f64,
    pub x_face: bool,
}

/// The direction's forward component is 1, so traversal t is perpendicular depth.
pub fn cast(world: &World<'_>, origin: (f64, f64), ray: (f64, f64)) -> Option<Hit> {
    cast_tiles(world.dimensions(), |x, y| world.tile(x, y), origin, ray)
}

pub(crate) fn cast_tiles(
    (width, height): (usize, usize),
    mut tile: impl FnMut(i32, i32) -> u8,
    origin: (f64, f64),
    ray: (f64, f64),
) -> Option<Hit> {
    let (ox, oy) = origin;
    let (dx, dy) = ray;
    if !ox.is_finite()
        || !oy.is_finite()
        || !dx.is_finite()
        || !dy.is_finite()
        || (dx == 0.0 && dy == 0.0)
        || !(0.0..width as f64).contains(&ox)
        || !(0.0..height as f64).contains(&oy)
    {
        return None;
    }
    let (mut x, mut y) = (ox.floor() as i32, oy.floor() as i32);
    let (sx, sy) = (if dx < 0.0 { -1 } else { 1 }, if dy < 0.0 { -1 } else { 1 });
    let (step_x, step_y) = (dx.abs().recip(), dy.abs().recip());
    let first = |pos: f64, cell: i32, sign: i32, delta: f64| {
        if !delta.is_finite() {
            f64::INFINITY
        } else if sign < 0 {
            (pos - f64::from(cell)) * delta
        } else {
            (f64::from(cell + 1) - pos) * delta
        }
    };
    let (mut tx, mut ty) = (first(ox, x, sx, step_x), first(oy, y, sy, step_y));
    for _ in 0..width + height + 2 {
        let x_face = tx <= ty;
        let depth = if x_face {
            x += sx;
            let hit = tx;
            tx += step_x;
            hit
        } else {
            y += sy;
            let hit = ty;
            ty += step_y;
            hit
        };
        let material = tile(x, y);
        if matches!(material, b'#' | b'D' | b'X') {
            let cross = if x_face {
                oy + depth * dy
            } else {
                ox + depth * dx
            };
            return Some(Hit {
                depth,
                material,
                u: cross - cross.floor(),
                x_face,
            });
        }
    }
    None
}

#[derive(Clone, Copy)]
struct Sprite {
    pose: EnemyPose,
    depth: f64,
    side: f64,
    material: u8,
    phase: u8,
    body: Option<hostility::Pose>,
}

#[derive(Clone, Copy, Default)]
struct EnemyPose {
    stride: f64,
    brace: f64,
    recoil: f64,
}

impl EnemyPose {
    fn from_actor(actor: Actor) -> Self {
        let remaining = f64::from(actor.timer.min(10));
        match actor.phase {
            1 if actor.timer != 0 => Self {
                stride: ((10.0 - remaining) * std::f64::consts::TAU / 10.0).sin() * 0.065,
                ..Self::default()
            },
            2 => Self {
                brace: remaining / 10.0,
                ..Self::default()
            },
            3 => Self {
                recoil: remaining / 10.0,
                ..Self::default()
            },
            _ => Self::default(),
        }
    }

    fn visible(self, u: f64, v: f64) -> bool {
        if v < 0.26 {
            let edge = self.recoil * 0.025;
            (0.27 + edge..0.73 - edge).contains(&u)
        } else if v < 0.68 {
            let shoulder = if v < 0.50 { self.brace * 0.03 } else { 0.0 };
            (0.08 - shoulder..0.92 + shoulder).contains(&u)
        } else {
            let stagger = self.stride * (v - 0.68) / 0.32;
            let left = (0.15 + stagger..0.42 + stagger).contains(&u);
            let right = (0.58 - stagger..0.85 - stagger).contains(&u);
            left || right
        }
    }
}

#[path = "hostility.rs"]
pub mod hostility;

#[derive(Default)]
pub struct ReticleMotion(Option<(f64, Instant)>);

pub fn sprint_opacity(sprint: f64) -> f64 {
    let t = ((sprint - 0.45) / 0.30).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

impl ReticleMotion {
    pub fn observe(&mut self, radius: u8, now: Instant) -> f64 {
        let target = f64::from(radius);
        let radius = self.0.map_or(target, |(previous, stamp)| {
            let elapsed = now.saturating_duration_since(stamp).as_secs_f64();
            target + (previous - target) * (-elapsed / 0.045).exp()
        });
        self.0 = Some((radius, now));
        radius
    }
}

#[derive(Default)]
pub struct Renderer {
    graphics_profile: crate::graphics_profile::GraphicsProfile,
    viewmodel_time: Duration,
    weapon_depth: Vec<f32>,
    hand_preview: Option<crate::runtime_anatomy::HandBuffers>,
    actor_raster_time: Duration,
    scene_times: [Duration; 3],
    reticle_motion: ReticleMotion,
    reticle_key: Option<(u8, u8)>,
    hostility_limit: usize,
    pub combat_intelligence_preview: bool,
    body_depth: Vec<f32>,
    body_motion: [hostility::Motion; MAX_ACTORS],
    depths: Vec<f64>,
    hits: Vec<Option<Hit>>,
    sprites: Vec<Sprite>,
    map: Vec<u8>,
}

/// Interpolates the stance component of eye height. The current authoritative
/// vertical displacement is added immediately, including during a stance change.
#[derive(Default)]
pub struct StanceCamera {
    transition: Option<StanceTransition>,
}

struct StanceTransition {
    level: u8,
    from: f64,
    target: f64,
    started: Instant,
}

impl StanceTransition {
    fn sample(&self, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(self.started).as_secs_f64();
        let t = (elapsed / 0.08).min(1.0);
        self.from + (self.target - self.from) * t
    }
}

impl StanceCamera {
    pub fn eye(&mut self, world: &World<'_>, now: Instant) -> f64 {
        if world.precise_vertical {
            return world.eye_subunits();
        }
        self.sample(
            world.hud[7],
            world.eye,
            world.height,
            world.hud[4] != 0,
            now,
        )
    }

    fn sample(&mut self, level: u8, eye: u8, jump: u8, paused: bool, now: Instant) -> f64 {
        let jump = f64::from(jump);
        let target = f64::from(eye) - jump;
        let previous = self
            .transition
            .as_ref()
            .filter(|pose| pose.level == level && !paused);
        if previous.is_none_or(|pose| pose.target != target) {
            self.transition = Some(StanceTransition {
                level,
                from: previous.map_or(target, |pose| pose.sample(now)),
                target,
                started: now,
            });
        }
        self.transition.as_ref().unwrap().sample(now) + jump
    }
}

/// Local presentation of consecutive, authorized movement samples.
#[derive(Default)]
pub struct PlanarCamera {
    previous: Option<PlanarSample>,
    segment: Option<(PlanarSample, PlanarSample, Instant)>,
}

#[derive(Clone, Copy)]
struct PlanarSample {
    x: u16,
    y: u16,
    tick: u16,
    level: u8,
}

impl PlanarCamera {
    pub fn observe(&mut self, world: &World<'_>, now: Instant) {
        self.update(
            PlanarSample {
                x: world.x,
                y: world.y,
                tick: world.tick,
                level: world.hud[7],
            },
            world.hud[4] != 0,
            now,
        );
    }

    fn update(&mut self, next: PlanarSample, paused: bool, now: Instant) {
        let before = self.previous.replace(next);
        if paused {
            self.segment = None;
        } else if let Some(before) = before {
            if before.level != next.level || before.tick != next.tick {
                let dx = before.x.abs_diff(next.x);
                let dy = before.y.abs_diff(next.y);
                // Beyond resolves X and Y separately. A diagonal shortcut
                // across a tile boundary may cut an obstructed corner.
                let safe_path = dx == 0
                    || dy == 0
                    || (before.x / 16 == next.x / 16 && before.y / 16 == next.y / 16);
                self.segment = (before.level == next.level
                    && before.tick.wrapping_add(1) == next.tick
                    && dx <= 2
                    && dy <= 2
                    && safe_path)
                    .then_some((before, next, now));
            }
        }
    }

    pub fn origin(&self, world: &World<'_>, now: Instant) -> (f64, f64) {
        self.position(now)
            .unwrap_or((f64::from(world.x) / 16.0, f64::from(world.y) / 16.0))
    }

    fn position(&self, now: Instant) -> Option<(f64, f64)> {
        let (before, next, started) = self.segment?;
        let alpha = (now.saturating_duration_since(started).as_secs_f64() * 60.0).min(1.0);
        let blend = |a, b| (f64::from(a) + (f64::from(b) - f64::from(a)) * alpha) / 16.0;
        Some((blend(before.x, next.x), blend(before.y, next.y)))
    }
}

/// Smooth only the part of a move inside the current authoritative tile.
/// The hit-test still covers the tile published by Brainfuck.
#[derive(Default)]
pub struct EnemyMotion {
    tracks: [EnemyTrack; MAX_ACTORS],
    level: Option<u8>,
}

#[derive(Default)]
struct EnemyTrack {
    actor: Actor,
    segment: Option<((f64, f64), Instant)>,
}

const ENEMY_SETTLE_SECONDS: f64 = 0.12;

pub(crate) fn enemy_dimensions(kind: u8) -> (f64, f64) {
    if kind == b'Z' {
        (0.68, 1.24)
    } else {
        (0.42, 0.78)
    }
}

pub(crate) fn surface_height(kind: u8) -> Option<f64> {
    match kind {
        b'D' => Some(DOOR_HEIGHT),
        b'#' | b'X' => Some(WALL_HEIGHT),
        _ => None,
    }
}

fn enemy_width(kind: u8) -> f64 {
    enemy_dimensions(kind).0
}

fn center(actor: Actor) -> (f64, f64) {
    (f64::from(actor.x) + 0.5, f64::from(actor.y) + 0.5)
}

impl EnemyTrack {
    fn observe(&mut self, actor: Actor, continuous: bool, clear: bool, now: Instant) {
        let old = std::mem::replace(&mut self.actor, actor);
        if !continuous || old.hp == 0 || actor.hp == 0 || old.kind != actor.kind || !clear {
            self.segment = None;
            return;
        }
        let dx = i16::from(actor.x) - i16::from(old.x);
        let dy = i16::from(actor.y) - i16::from(old.y);
        match dx.abs() + dy.abs() {
            0 => {}
            1 => {
                let (x, y) = center(actor);
                let travel = (1.0 - enemy_width(actor.kind)) * 0.5;
                self.segment = Some((
                    (x - f64::from(dx) * travel, y - f64::from(dy) * travel),
                    now,
                ));
            }
            _ => self.segment = None,
        }
    }

    fn position(&self, now: Instant) -> (f64, f64) {
        let end = center(self.actor);
        let Some((start, at)) = self.segment else {
            return end;
        };
        let t = (now.saturating_duration_since(at).as_secs_f64() / ENEMY_SETTLE_SECONDS).min(1.0);
        let blend = t * (2.0 - t);
        (
            start.0 + (end.0 - start.0) * blend,
            start.1 + (end.1 - start.1) * blend,
        )
    }
}

impl EnemyMotion {
    pub fn observe(&mut self, world: &World<'_>, now: Instant) {
        let level = world.hud[7];
        let continuous = self.level.replace(level) == Some(level) && world.hud[4] == 0;
        let clear = |actor: Actor| {
            !matches!(
                world.tile(i32::from(actor.x), i32::from(actor.y)),
                b'#' | b'D' | b'X'
            )
        };
        for (track, actor) in self.tracks.iter_mut().zip(world.actors) {
            track.observe(actor, continuous, clear(track.actor) && clear(actor), now);
        }
    }

    pub fn positions(&self, now: Instant) -> [(f64, f64); MAX_ACTORS] {
        std::array::from_fn(|index| self.tracks[index].position(now))
    }
}

#[derive(Default)]
pub struct WeaponMotion {
    offset: (f64, f64),
    last_motion: Option<Instant>,
}

impl WeaponMotion {
    pub fn push(&mut self, dx: f32, dy: f32, now: Instant) {
        if !dx.is_finite() || !dy.is_finite() {
            return;
        }
        let (x, y) = self.sample(now);
        self.offset = (
            (x - f64::from(dx) * 0.22).clamp(-8.0, 8.0),
            (y - f64::from(dy) * 0.18).clamp(-6.0, 6.0),
        );
        self.last_motion = Some(now);
    }

    pub fn sample(&self, now: Instant) -> (f64, f64) {
        let decay = self.last_motion.map_or(0.0, |last| {
            (-now.saturating_duration_since(last).as_secs_f64() * 15.0).exp()
        });
        (self.offset.0 * decay, self.offset.1 * decay)
    }
}

#[derive(Default)]
pub struct WeaponPose {
    pub sprint: f64,
    pub sliding: bool,
    pub sway: (f64, f64),
    pub vibration: f64,
    pub ads: f64,
    pub rifle_recoil: f64,
    pub layered_viewmodel: bool,
    pub spread: Option<u8>,
}

pub struct RenderPose {
    pub origin: (f64, f64),
    pub eye_subunits: f64,
    pub enemies: [(f64, f64); MAX_ACTORS],
    pub hitboxes: bool,
    pub kinetic_weapon: Option<WeaponPose>,
}

/// Interpolate the angular interval between the established integer headings.
/// Integer inputs retain the historical vector exactly.
pub(crate) fn precise_look(yaw: u8, pitch: u8, fraction: (f64, f64)) -> ((f64, f64), f64) {
    let (x, y) = aim_vector(yaw);
    let direction = if fraction.0 == 0.0 {
        (x, y)
    } else {
        let stride = if fraction.0 > 0.0 { 1 } else { -1 };
        let (nx, ny) = aim_vector(yaw.wrapping_add_signed(stride));
        let arc = (x * ny - y * nx).atan2(x * nx + y * ny);
        let (sin, cos) = (arc * fraction.0.abs()).sin_cos();
        (x * cos - y * sin, x * sin + y * cos)
    };
    (direction, (f64::from(pitch) + fraction.1).clamp(0.0, 16.0))
}

#[cfg(test)]
mod mouse_precision_tests {
    use super::*;
    use crate::controls::Controls;

    #[test]
    fn same_packet_turns_with_immediate_fraction_at_every_presentation_rate() {
        let run = |fps, delta, count| {
            let mut controls = Controls::new(true);
            let mut packets = Vec::new();
            controls.focus(true, &mut packets);
            let mut heading = 0i32;
            let mut samples = 0;
            for tick in 0..count {
                controls.relative(delta, &mut packets);
                for packet in packets.chunks_exact(3) {
                    assert_eq!(packet[0], 130);
                    heading += i32::from(i16::from_le_bytes([packet[1], packet[2]]));
                }
                packets.clear();
                for _ in 0..((tick + 1) * fps / 60 - tick * fps / 60) {
                    let ((x, y), _) = precise_look(heading as u8, 8, controls.look_fraction());
                    assert!((x * x + y * y - 1.0).abs() < 1e-12);
                    samples += 1;
                }
            }
            assert!(samples > 0);
            (heading, controls.look_fraction())
        };
        for turn in [64, 128, 256] {
            for rate in [30, 60, 120] {
                assert_eq!(run(rate, 0.25, turn * 4), (turn as i32, (0.0, 0.0)));
                assert_eq!(run(rate, -32.0, turn / 32).0, -(turn as i32));
            }
        }
        let (integer, fraction) = run(120, 0.25, 1);
        assert_eq!(integer, 0);
        assert_ne!(precise_look(0, 8, fraction).0, aim_vector(0));
    }

    #[test]
    fn wrap_reversal_and_pitch_stops_do_not_jump() {
        let a = precise_look(255, 8, (0.75, 0.125));
        let b = precise_look(0, 8, (-0.25, 0.125));
        assert!((a.0.0 - b.0.0).abs() < 1e-12 && (a.0.1 - b.0.1).abs() < 1e-12);
        assert_eq!(a.1, 8.125);
        let mut controls = Controls::new(true);
        let mut packets = Vec::new();
        controls.focus(true, &mut packets);
        controls.vertical(-0.75, &mut packets);
        controls.clamp_look_fraction(16);
        controls.vertical(0.125, &mut packets);
        assert_eq!(precise_look(0, 16, controls.look_fraction()).1, 15.875);
        controls.relative(0.125, &mut packets);
        controls.relative(-0.125, &mut packets);
        assert_eq!(controls.look_fraction().0, 0.0);
        controls.pause(&mut packets);
        assert_eq!(controls.look_fraction(), (0.0, 0.0));
    }
}

pub(crate) fn aim_vector(yaw: u8) -> (f64, f64) {
    let angle = f64::from(yaw) * std::f64::consts::TAU / 256.0;
    let x = (64.0 * angle.cos()).round();
    let y = (64.0 * angle.sin()).round();
    let norm = x.hypot(y);
    (x / norm, y / norm)
}

fn span(start: f64, end: f64, limit: usize) -> std::ops::Range<usize> {
    start.floor().clamp(0.0, limit as f64) as usize..end.ceil().clamp(0.0, limit as f64) as usize
}

fn shade(color: [u8; 3], depth: f64) -> [u8; 3] {
    let light = (1.0 / (1.0 + depth.max(0.0) * 0.10)).max(0.28);
    color.map(|value| (f64::from(value) * light) as u8)
}

impl Renderer {
    pub fn enable_anatomical_preview(&mut self, enabled: bool) {
        self.hand_preview = enabled.then(|| {
            crate::runtime_anatomy::asset();
            crate::runtime_anatomy::HandBuffers::default()
        });
    }

    pub fn anatomy_times(&self) -> [Duration; 2] {
        self.hand_preview
            .as_ref()
            .map_or([Duration::ZERO; 2], |hand| hand.times)
    }

    pub fn set_graphics_profile(&mut self, profile: crate::graphics_profile::GraphicsProfile) {
        self.graphics_profile = profile;
    }

    pub fn enable_hostility_preview(&mut self, enabled: bool) {
        self.limit_hostility_preview(if enabled { MAX_ACTORS } else { 0 });
    }

    pub fn limit_hostility_preview(&mut self, limit: usize) {
        self.hostility_limit = limit.min(MAX_ACTORS);
    }

    /// Background, walls, and HUD/reticle composition.
    pub fn scene_times(&self) -> [Duration; 3] {
        self.scene_times
    }

    pub fn actor_raster_time(&self) -> Duration {
        self.actor_raster_time
    }

    pub fn buffer_capacities(&self) -> [usize; 6] {
        [
            self.depths.capacity(),
            self.hits.capacity(),
            self.sprites.capacity(),
            self.map.capacity(),
            self.weapon_depth.capacity(),
            self.body_depth.capacity(),
        ]
    }

    pub fn viewmodel_time(&self) -> Duration {
        self.viewmodel_time
    }

    pub fn draw(
        &mut self,
        world: &World<'_>,
        lens: Lens,
        options: Options,
        rgb: &mut Vec<u8>,
        font: impl Fn(char) -> Option<[u8; 8]>,
    ) -> Duration {
        self.draw_with_pose(
            world,
            lens,
            options,
            rgb,
            font,
            RenderPose {
                origin: (f64::from(world.x) / 16.0, f64::from(world.y) / 16.0),
                eye_subunits: world.eye_subunits(),
                enemies: world.actors.map(center),
                hitboxes: false,
                kinetic_weapon: None,
            },
        )
    }

    pub fn draw_with_pose(
        &mut self,
        world: &World<'_>,
        lens: Lens,
        options: Options,
        rgb: &mut Vec<u8>,
        font: impl Fn(char) -> Option<[u8; 8]>,
        pose: RenderPose,
    ) -> Duration {
        self.draw_with_look(world, lens, options, rgb, font, pose, (0.0, 0.0))
    }

    pub fn draw_with_look(
        &mut self,
        world: &World<'_>,
        lens: Lens,
        options: Options,
        rgb: &mut Vec<u8>,
        font: impl Fn(char) -> Option<[u8; 8]>,
        RenderPose {
            origin,
            eye_subunits,
            enemies,
            hitboxes,
            kinetic_weapon,
        }: RenderPose,
        fraction: (f64, f64),
    ) -> Duration {
        let (width, height) = lens.size;
        let view = height - 12;
        rgb.resize(width * height * 3, 0);
        self.depths.resize(lens.rays, f64::INFINITY);
        let industrial =
            self.graphics_profile == crate::graphics_profile::GraphicsProfile::Industrial;
        use crate::industrial::Surface;
        let eye = eye_subunits / 16.0;
        let ((fx, fy), pitch) = precise_look(world.yaw, world.pitch, fraction);
        let horizon = view as f64 / 2.0 + (pitch - 8.0) * lens.focal / 8.0;
        let started = Instant::now();
        self.hits.clear();
        for ray in 0..lens.rays {
            let plane = ((ray as f64 + 0.5) * width as f64 / lens.rays as f64 - width as f64 / 2.0)
                / lens.focal;
            self.hits
                .push(cast(world, origin, (fx - fy * plane, fy + fx * plane)));
        }
        let raycasting = started.elapsed();
        let stage = Instant::now();
        for (y, row) in rgb[..width * view * 3]
            .chunks_exact_mut(width * 3)
            .enumerate()
        {
            let offset = y as f64 + 0.5 - horizon;
            if industrial {
                let vertical = if offset < 0.0 {
                    (WALL_HEIGHT - eye).max(0.1)
                } else {
                    eye
                };
                let dist = vertical * lens.focal / offset.abs().max(0.1);
                let surface = if offset < 0.0 {
                    Surface::Grate
                } else {
                    Surface::Floor
                };
                let step = dist / lens.focal;
                let depth = dist.min(40.0);
                let color = [30, 37, 43];
                if dist >= 40.0 {
                    for pixel in row.chunks_exact_mut(3) {
                        pixel.copy_from_slice(&color);
                    }
                } else {
                    let fixed = |coordinate: f64| (coordinate * 65536.0).round() as i32;
                    let mut u =
                        fixed(origin.0 + fx * dist + fy * (width as f64 / 2.0 - 0.5) * step);
                    let mut v =
                        fixed(origin.1 + fy * dist - fx * (width as f64 / 2.0 - 0.5) * step);
                    let du = fixed(-fy * step);
                    let dv = fixed(fx * step);
                    let sampler = surface.plane_sampler(step * 128.0);
                    let light = ((256.0 / (1.0 + depth * 0.10)).max(72.0)) as u16;
                    for pixel in row.chunks_exact_mut(3) {
                        let texel = sampler.sample(u, v);
                        pixel.copy_from_slice(&texel.map(|c| ((u16::from(c) * light) >> 8) as u8));
                        u += du;
                        v += dv;
                    }
                }
                continue;
            }
            let color = if offset <= 0.0 {
                [18, 29, 39]
            } else {
                let distance = eye * lens.focal / offset.abs().max(0.1);
                let (wx, wy) = (origin.0 + fx * distance, origin.1 + fy * distance);
                if distance >= 40.0 {
                    [39, 47, 55]
                } else if wy.fract().abs() < 0.05 || wx.fract().abs() < 0.05 {
                    [54, 67, 74]
                } else {
                    let across = distance / lens.focal;
                    for (x, pixel) in row.chunks_exact_mut(3).enumerate() {
                        let cross = (x as f64 + 0.5 - width as f64 / 2.0) * across;
                        let (u, v) = (wx - fy * cross, wy + fx * cross);
                        // Map positions and the 40-cell floor cutoff bound these coordinates.
                        let line = (u - f64::from(u as i32)).abs() < 0.035
                            || (v - f64::from(v as i32)).abs() < 0.035;
                        pixel.copy_from_slice(if line { &[54, 67, 74] } else { &[39, 47, 55] });
                    }
                    continue;
                }
            };
            for pixel in row.chunks_exact_mut(3) {
                pixel.copy_from_slice(&color);
            }
        }
        self.scene_times[0] = stage.elapsed();
        let stage = Instant::now();
        for (ray, hit) in self.hits.iter().copied().enumerate() {
            let Some(hit) = hit else {
                self.depths[ray] = f64::INFINITY;
                continue;
            };
            self.depths[ray] = hit.depth;
            let depth = hit.depth.max(NEAR);
            let top_height = match hit.material {
                b'#' => WALL_HEIGHT,
                b'D' => DOOR_HEIGHT,
                _ => 1.2,
            };
            let top = horizon + (eye - top_height) * lens.focal / depth;
            let bottom = horizon + eye * lens.focal / depth;
            let cols =
                ((ray * width).div_ceil(lens.rays))..(((ray + 1) * width).div_ceil(lens.rays));
            let u = (hit.u * 16.0) as usize;
            let mut previous_v = usize::MAX;
            let mut color = [0; 3];
            for y in span(top, bottom, view) {
                let v =
                    (((y as f64 + 0.5 - top) / (bottom - top)).clamp(0.0, 0.999) * 16.0) as usize;
                if industrial && hit.material != b'X' {
                    let vf = ((y as f64 + 0.5 - top) / (bottom - top)).clamp(0.0, 0.999);
                    let phase = ray / 2;
                    let surface = match hit.material {
                        b'D' if (2..14).contains(&u) && (2..15).contains(&v) => Surface::Panel,
                        b'D' => Surface::Steel,
                        _ if vf < 0.08 => Surface::BrushedMetal,
                        _ if vf > 0.88 => Surface::Polymer,
                        _ if hit.x_face => Surface::WornConcrete,
                        _ => Surface::Concrete,
                    };
                    let texel = surface.sample(hit.u, vf, 128.0 / (bottom - top).max(1.0));
                    color = shade(texel, depth);
                    // A thin accent changes only presentation and shares wall depth.
                    if options.effects
                        && hit.material == b'#'
                        && hit.x_face
                        && (0.11..0.13).contains(&vf)
                    {
                        color = shade(
                            Surface::Emissive.sample(hit.u, vf + (phase % 2) as f64 / 32.0, 2.0),
                            depth * 0.5,
                        );
                    }
                } else if previous_v != v {
                    previous_v = v;
                    let material = match hit.material {
                        b'#' => {
                            if hit.x_face {
                                b'W'
                            } else {
                                b'V'
                            }
                        }
                        b'D' if (2..14).contains(&u) && (2..15).contains(&v) => b'd',
                        other => other,
                    };
                    color = shade(materials::pixel(material, 2, u, v, options.effects), depth);
                }
                for x in cols.clone() {
                    put(rgb, width, x, y, color);
                }
            }
        }
        self.scene_times[1] = stage.elapsed();
        let actor_started = Instant::now();
        self.sprites.clear();
        let sprites = &mut self.sprites;
        let mut register = |x, y, material, phase, pose, body| {
            let (dx, dy) = (x - origin.0, y - origin.1);
            let depth = dx * fx + dy * fy;
            if depth >= NEAR {
                let side = dy * fx - dx * fy;
                sprites.push(Sprite {
                    pose,
                    depth,
                    side,
                    material,
                    phase,
                    body,
                });
            }
        };
        let now = Instant::now();
        let mut remaining = self.hostility_limit;
        for (index, (actor, (x, y))) in world.actors.into_iter().zip(enemies).enumerate() {
            if actor.hp != 0 || actor.timer != 0 {
                let depth = (x - origin.0) * fx + (y - origin.1) * fy;
                let body = if remaining > 0
                    && depth > 0.35
                    && matches!(actor.kind, b'E' | b'S' | b'T')
                {
                    remaining -= 1;
                    let mut pose =
                        self.body_motion[index].observe(world.hud[7], index, (x, y), actor, now);
                    if self.combat_intelligence_preview {
                        pose.enhance(actor, (origin.0 - x, origin.1 - y));
                    }
                    Some(pose)
                } else {
                    None
                };
                register(
                    x,
                    y,
                    actor.kind,
                    if actor.timer == 0 { 0 } else { actor.phase },
                    if world.precise_vertical {
                        EnemyPose::from_actor(actor)
                    } else {
                        EnemyPose::default()
                    },
                    body,
                );
            }
        }
        let (map_w, map_h) = world.dimensions();
        for y in 0..map_h {
            for x in 0..map_w {
                let tile = world.tile(x as i32, y as i32);
                if b"ACGHK".contains(&tile) {
                    register(
                        x as f64 + 0.5,
                        y as f64 + 0.5,
                        tile,
                        0,
                        EnemyPose::default(),
                        None,
                    );
                }
            }
        }
        self.sprites
            .sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));
        if remaining != self.hostility_limit {
            self.body_depth.resize(width * view, 0.0);
            self.body_depth.fill(0.0);
        } else {
            self.body_depth.clear();
        }
        for sprite in &self.sprites {
            if let Some(pose) = sprite.body {
                hostility::draw(
                    &mut self.body_depth,
                    &self.depths,
                    rgb,
                    lens,
                    horizon,
                    eye,
                    (sprite.side, sprite.depth),
                    pose,
                    options.effects,
                    (fx, fy),
                );
            } else {
                Self::sprite(
                    &self.depths,
                    &mut self.body_depth,
                    *sprite,
                    lens,
                    horizon,
                    eye,
                    view,
                    rgb,
                    options.effects,
                );
            }
        }
        self.actor_raster_time = actor_started.elapsed();
        if hitboxes {
            for (actor, position) in world.actors.into_iter().zip(enemies) {
                if actor.hp > 0 {
                    let volumes = crate::spatial_protocol::render_hitboxes(actor, position);
                    self.hitbox_edges(lens, (origin, (fx, fy), eye, horizon), volumes, rgb);
                }
            }
        }
        let viewmodel_started = Instant::now();
        let reticle = kinetic_weapon
            .as_ref()
            .and_then(|pose| pose.spread.map(|radius| (radius, pose.ads, pose.sprint)));
        if let Some(pose) = kinetic_weapon {
            kinetic_viewmodel(
                world,
                width,
                view,
                rgb,
                &mut self.weapon_depth,
                self.hand_preview.as_mut(),
                pose,
                options.effects,
            );
        } else {
            weapon(world, width, view, rgb, options.effects);
        }
        self.viewmodel_time = viewmodel_started.elapsed();
        let stage = Instant::now();
        self.map.clear();
        let (px, py) = (usize::from(world.x / 16), usize::from(world.y / 16));
        let arrow = b">v<^"[usize::from(world.yaw.wrapping_add(32) / 64)];
        for y in 0..map_h {
            for x in 0..map_w {
                self.map.push(if x == px && y == py {
                    arrow
                } else {
                    world.explored(x, y)
                });
            }
            self.map.push(b'\n');
        }
        let frame = hybrid::overlay_frame(&world.hud, (map_w, map_h), &self.map);
        hybrid::overlay(&frame, lens.size, options, rgb, font, reticle.is_none());
        if let Some((radius, ads, sprint)) = reticle {
            let key = Some((world.hud[7], world.hud[1]));
            if self.reticle_key != key {
                self.reticle_key = key;
                self.reticle_motion = ReticleMotion::default();
            }
            let smooth = self.reticle_motion.observe(radius, Instant::now());
            let opacity = sprint_opacity(sprint);
            if world.hud[4] == 0 && world.hud[5] == 0 && opacity > 0.0 && ads < 0.9 {
                gunplay_reticle(rgb, lens, world.hud[1], smooth, opacity);
            }
        }
        self.scene_times[2] = stage.elapsed();
        raycasting
    }

    fn hitbox_edges(
        &self,
        lens: Lens,
        (origin, (fx, fy), eye, horizon): ((f64, f64), (f64, f64), f64, f64),
        volumes: [[(i64, i64); 3]; 3],
        rgb: &mut [u8],
    ) {
        let (width, height) = lens.size;
        for volume in volumes {
            for corner in 0..8 {
                for axis in 0..3 {
                    if corner & (1 << axis) != 0 {
                        continue;
                    }
                    for sample in 0..=48 {
                        let [x, y, z] = std::array::from_fn(|i| {
                            let (low, high) = volume[i];
                            let t = if i == axis {
                                f64::from(sample) / 48.0
                            } else {
                                f64::from((corner >> i) & 1)
                            };
                            (low as f64 + (high - low) as f64 * t) / 256.0
                        });
                        let (dx, dy) = (x - origin.0, y - origin.1);
                        let depth = dx * fx + dy * fy;
                        if depth < NEAR {
                            continue;
                        }
                        let screen_x =
                            width as f64 * 0.5 + (dy * fx - dx * fy) * lens.focal / depth;
                        let screen_y = horizon + (eye - z) * lens.focal / depth;
                        if (0.0..width as f64).contains(&screen_x)
                            && (0.0..(height - 12) as f64).contains(&screen_y)
                        {
                            let (x, y) = (screen_x as usize, screen_y as usize);
                            if depth < self.depths[x * lens.rays / width] {
                                put(rgb, width, x, y, [90, 250, 178]);
                            }
                        }
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn sprite(
        walls: &[f64],
        actor_depth: &mut [f32],
        sprite: Sprite,
        lens: Lens,
        horizon: f64,
        eye: f64,
        view: usize,
        rgb: &mut [u8],
        effects: bool,
    ) {
        let width = lens.size.0;
        let (height, wide, material) = match sprite.material {
            b'Z' => {
                let (w, h) = enemy_dimensions(sprite.material);
                (h, w, b'C')
            }
            b'E' | b'S' | b'T' => {
                let (w, h) = enemy_dimensions(sprite.material);
                (h, w, b'S')
            }
            b'C' => (0.135, 0.19, b'A'),
            material => (0.135, 0.19, material),
        };
        let scale = lens.focal / sprite.depth;
        let center = width as f64 / 2.0 + sprite.side * scale;
        let left = center - wide * scale / 2.0;
        let bottom = horizon + eye * scale;
        let top = bottom - height * scale;
        for x in span(left, left + wide * scale, width) {
            if sprite.depth >= walls[x * lens.rays / width] {
                continue;
            }
            let u = ((x as f64 + 0.5 - left) / (wide * scale)).clamp(0.0, 0.999);
            for y in span(top, bottom, view) {
                let v = ((y as f64 + 0.5 - top) / (height * scale)).clamp(0.0, 0.999);
                let visible = match sprite.material {
                    b'Z' | b'E' | b'S' | b'T' if sprite.phase == 4 => v > 0.80,
                    b'Z' | b'E' | b'S' | b'T' => sprite.pose.visible(u, v),
                    b'K' => {
                        ((u - 0.33).abs() + (v - 0.40).abs() < 0.30)
                            || ((0.38..0.90).contains(&u) && (0.38..0.58).contains(&v))
                    }
                    _ => (0.06..0.94).contains(&u) && v > 0.18,
                };
                if visible {
                    if let Some(nearer) = actor_depth.get_mut(y * width + x) {
                        let inverse = sprite.depth.recip() as f32;
                        if inverse <= *nearer {
                            continue;
                        }
                        *nearer = inverse;
                    }
                    let light = if sprite.phase == 3 { 4 } else { 2 };
                    let mut color = materials::pixel(
                        material,
                        light,
                        (u * 16.0) as usize,
                        (v * 16.0) as usize,
                        effects,
                    );
                    if v < 0.19
                        && matches!(sprite.material, b'Z' | b'E' | b'S' | b'T')
                        && ((0.32..0.43).contains(&u) || (0.57..0.68).contains(&u))
                    {
                        color = [242, 116, 73];
                    }
                    if effects && sprite.pose.recoil > 0.0 {
                        color[0] = color[0].saturating_add((sprite.pose.recoil * 44.0) as u8);
                    }
                    put(rgb, width, x, y, shade(color, sprite.depth));
                }
            }
        }
    }
}

fn gunplay_reticle(rgb: &mut [u8], lens: Lens, slot: u8, radius: f64, opacity: f64) {
    let (width, height) = lens.size;
    let view = height - 12;
    let mut pixel = |dx: isize, dy: isize| {
        let (x, y) = (width as isize / 2 + dx, view as isize / 2 + dy);
        if x > 0 && x < width as isize - 1 && y > 0 && y < view as isize - 1 {
            let (x, y) = (x as usize, y as usize);
            let blend = |rgb: &mut [u8], px: usize, py: usize, tint: [u8; 3]| {
                let offset = (py * width + px) * 3;
                for (channel, target) in rgb[offset..offset + 3].iter_mut().zip(tint) {
                    *channel = (f64::from(*channel) * (1.0 - opacity) + f64::from(target) * opacity)
                        .round() as u8;
                }
            };
            for (px, py) in [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)] {
                let index = (py * width + px) * 3;
                if rgb[index..index + 3] != [223, 246, 245] {
                    if opacity == 1.0 {
                        blend(rgb, px, py, [18, 23, 31]);
                    }
                }
            }
            blend(rgb, x, y, [223, 246, 245]);
        }
    };
    reticle_pixels(lens, slot, radius, pixel);
}

pub fn lab_reticle_pixels(
    lens: Lens,
    slot: u8,
    radius: f64,
    mp5: bool,
    mut pixel: impl FnMut(isize, isize),
) {
    if !mp5 {
        return reticle_pixels(lens, slot, radius, pixel);
    }
    let scale = (lens.size.0 / 320).max(1) as isize;
    let gap = ((lens.focal * radius / 256.).round() as isize).max(scale * 2);
    pixel(0, 0);
    for offset in 0..2 * scale {
        for (x, y) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            pixel(x * (gap + offset), y * (gap + offset));
        }
    }
}

pub fn reticle_pixels(lens: Lens, slot: u8, radius: f64, mut pixel: impl FnMut(isize, isize)) {
    let width = lens.size.0;
    let scale = (width / 320).max(1) as isize;
    let gap = ((lens.focal * radius / 256.0).round() as isize).max(scale * 2);
    pixel(0, 0);
    if slot == 2 {
        return;
    }
    if slot == 1 {
        for offset in -scale..=scale {
            for sign in [-1, 1] {
                pixel(offset, sign * gap);
                pixel(sign * gap, offset);
            }
            let diagonal = gap * 5 / 7;
            for (x_sign, y_sign) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
                pixel(x_sign * (diagonal + offset), y_sign * (diagonal - offset));
            }
        }
    } else {
        for offset in 0..(if slot == 3 { 4 } else { 2 }) * scale {
            for sign in [-1, 1] {
                pixel(sign * (gap + offset), 0);
                if offset < 2 * scale {
                    pixel(0, sign * (gap + offset));
                }
            }
        }
    }
}

#[cfg(test)]
mod gunplay_reticle_tests {
    use super::*;

    #[test]
    fn sprint_cutoff_reproduction_and_time_based_recovery() {
        let samples = [0.64, 0.65, 0.66];
        assert_eq!(samples.map(|value| value < 0.65), [true, false, false]);
        let fade = samples.map(sprint_opacity);
        assert!(fade[0] > fade[1] && fade[1] > fade[2]);
        assert!(fade[0] - fade[2] < 0.11);
        let run = |step| {
            let mut state = ReticleMotion::default();
            let start = Instant::now();
            state.observe(8, start);
            for ms in (0..90).step_by(step) {
                state.observe(26, start + Duration::from_millis(ms));
            }
            state.observe(26, start + Duration::from_millis(90))
        };
        assert!((run(30) - run(15)).abs() < 1e-9);
    }

    #[test]
    fn shotgun_arc_tracks_the_projected_query_radius_at_each_fov() {
        for size in [(320, 200), (640, 360), (960, 540)] {
            for fov in [60.0, 75.0, 90.0, 105.0] {
                let lens = Lens::new(size, size.0, fov).unwrap();
                let radius = 26;
                let expected = (lens.focal * f64::from(radius) / 256.0).round() as usize;
                let mut rgb = vec![0; size.0 * size.1 * 3];
                gunplay_reticle(&mut rgb, lens, 1, f64::from(radius), 1.0);
                let mid = (size.1 - 12) / 2 * size.0 + size.0 / 2;
                for side in [mid - expected, mid + expected] {
                    assert_eq!(rgb[side * 3..side * 3 + 3], [223, 246, 245]);
                }
            }
        }
    }

    #[test]
    fn silhouettes_are_distinct_and_radius_expands_outward() {
        for size in [(320, 200), (640, 360), (960, 540)] {
            let lens = Lens::new(size, size.0, 90.0).unwrap();
            let draw = |slot, radius| {
                let mut rgb = vec![0; size.0 * size.1 * 3];
                gunplay_reticle(&mut rgb, lens, slot, f64::from(radius), 1.0);
                rgb
            };
            let variants = [draw(0, 8), draw(1, 8), draw(2, 0), draw(3, 8)];
            for (index, image) in variants.iter().enumerate() {
                assert!(!variants[..index].contains(image));
            }
            let extent = |rgb: &[u8]| {
                rgb.chunks_exact(3)
                    .enumerate()
                    .filter(|(_, p)| *p == [223, 246, 245])
                    .map(|(i, _)| (i % size.0).abs_diff(size.0 / 2))
                    .max()
            };
            assert_eq!(extent(&variants[2]), Some(0));
            assert!(extent(&draw(3, 32)) > extent(&variants[3]));
        }
    }
}

pub(crate) fn weapon_vibration(tick: u16, shot: f64, intensity: f64) -> f64 {
    let sign = if tick & 1 == 0 { 1.0 } else { -1.0 };
    sign * shot.clamp(0.0, 1.0).powi(2) * intensity * 2.0
}

pub(crate) fn volume_pose(
    world: &World<'_>,
    weapon: crate::viewmodel::volume::Weapon,
    sprint: f64,
    sliding: bool,
    (sway_x, sway_y): (f64, f64),
    ads: f64,
    shot: f64,
    bob: f64,
    ring: f64,
) -> crate::viewmodel::volume::Pose {
    let slot = world.hud[1];
    let vertical = f64::from(world.vertical_velocity) / 24.0;
    let stance = (192.0 - f64::from(world.spatial_eye() - world.vertical_position)) / 192.0;
    crate::viewmodel::volume::Pose {
        weapon,
        swing: (f32::from(world.swing) / 8.0).clamp(0.0, 1.0),
        guard: slot == 2 && world.hud[3] != 0,
        ads: ads as f32,
        sprint: sprint as f32,
        sliding,
        recoil: shot as f32,
        shake: (ring * 0.012) as f32,
        reload: world.hud[5],
        switching: world.switching,
        motion: [
            (sway_x * 0.009 + bob * 0.012) as f32,
            (sway_y * 0.009 + vertical * 0.02 + stance * 0.08) as f32,
        ],
    }
}

fn kinetic_viewmodel(
    world: &World<'_>,
    width: usize,
    view: usize,
    rgb: &mut [u8],
    weapon_depth: &mut Vec<f32>,
    hands: Option<&mut crate::runtime_anatomy::HandBuffers>,
    WeaponPose {
        sprint,
        sliding,
        sway,
        vibration,
        ads,
        rifle_recoil,
        layered_viewmodel,
        ..
    }: WeaponPose,
    effects: bool,
) {
    if sliding && effects {
        let phase = usize::from(world.tick % 10);
        for lane in 0..6 {
            let x = width * (lane + 1) / 7;
            for offset in 0..10 {
                let y = view.saturating_sub(1 + offset + phase * 2);
                let skew = (x as isize - width as isize / 2) * offset as isize / width as isize;
                let x = x.saturating_add_signed(skew);
                put(rgb, width, x, y, [65, 79, 87]);
            }
        }
    }
    let slot = world.hud[1];
    let scale = (width / 160).max(1) as i32;
    let shot = if effects && slot != 2 {
        f64::from(world.flash) / if slot == 3 { 4.0 } else { 8.0 }
    } else {
        0.0
    };
    let bob = if effects {
        (f64::from(world.bob) * 0.24).sin()
    } else {
        0.0
    };
    let (sway_x, sway_y) = if effects { sway } else { (0.0, 0.0) };
    let ring = weapon_vibration(world.tick, shot, vibration);
    // BFS supplies the presentation adapter for both Nightfall and Genesis.
    if let Some(weapon) =
        crate::viewmodel::volume::Weapon::from_slot(slot).filter(|_| !layered_viewmodel)
    {
        crate::viewmodel::volume::draw_preview(
            rgb,
            width,
            view,
            weapon_depth,
            hands,
            volume_pose(
                world,
                weapon,
                sprint,
                sliding,
                (sway_x, sway_y),
                ads,
                shot,
                bob,
                ring,
            ),
        );
        return;
    }
    let knife_guard = world.precise_vertical && slot == 2 && world.hud[3] != 0;
    let tilt = if slot == 2 {
        if knife_guard { -0.12 } else { -0.35 }
    } else if sliding {
        0.63
    } else {
        -0.78 * sprint
    };
    let posture = if world.precise_vertical {
        let eye = world.spatial_eye() - world.vertical_position;
        let crouch = (1.0 - f64::from(eye) / 192.0).clamp(0.0, 1.0);
        let airborne = f64::from(world.vertical_velocity) / 24.0;
        let drop = if effects {
            airborne.clamp(-1.0, 1.0) * 2.0
        } else {
            0.0
        };
        (crouch * 4.0 - drop, airborne.clamp(-1.0, 1.0) * 0.05)
    } else {
        (0.0, 0.0)
    };
    let (sin, cos) = (tilt + sway_x * 0.018 + ring * 0.02 + posture.1).sin_cos();
    let swing = if slot == 2 {
        f64::from(world.swing) / 12.0
    } else {
        0.0
    };
    let perspective = world
        .precise_vertical
        .then(|| crate::viewmodel::Perspective::new(slot, ads));
    let grip = perspective.map_or(0.0, |projection| projection.grip_offset) * (1.0 - sprint);
    let lateral_motion = if world.precise_vertical {
        (bob * 2.0 + sway_x * f64::from(scale)) * (1.0 - ads) + ring * f64::from(scale)
    } else {
        bob * 2.0 + (sway_x * (1.0 - ads * 0.8) + ring) * f64::from(scale)
    };
    let center = width as f64 * (0.50 + sprint * 0.20 + swing * 0.14)
        + grip * f64::from(scale)
        + lateral_motion;
    let lift = if knife_guard {
        7.0
    } else if slot == 1 {
        5.0
    } else {
        3.0
    };
    let reload_ticks = match slot {
        1 => 60.0,
        3 => 54.0,
        _ => 45.0,
    };
    let transition = |remaining: u8, duration: f64| {
        (std::f64::consts::PI * (f64::from(remaining) / duration).min(1.0)).sin()
    };
    let lower =
        13.0 * transition(world.hud[5], reload_ticks) + 10.0 * transition(world.switching, 15.0);
    let bottom = view as f64
        - f64::from(scale)
            * (lift + sprint * 3.0 + shot * 4.0 - bob - sway_y + ads * 4.0 - lower - posture.0
                + if slot == 3 && effects {
                    rifle_recoil * 5.0
                } else {
                    0.0
                });
    let project = |u: i32, v: i32| {
        let (u, v) = perspective.map_or((f64::from(u), f64::from(v)), |projection| {
            projection.point(u, v)
        });
        let size = if world.precise_vertical && slot == 2 {
            if knife_guard { 1.31 } else { 1.22 }
        } else {
            1.0
        };
        let (u, v) = (u * f64::from(scale) * size, v * f64::from(scale) * size);
        (
            (center + u * cos - v * sin).round() as i32,
            (bottom + u * sin + v * cos).round() as i32,
        )
    };
    let mut pixel = |u, v, color: [u8; 3]| {
        let (x, y) = project(u, v);
        for yy in y..y + scale {
            for xx in x..x + scale {
                if (0..width as i32).contains(&xx) && (0..view as i32).contains(&yy) {
                    put(rgb, width, xx as usize, yy as usize, color);
                }
            }
        }
    };
    if world.precise_vertical {
        crate::viewmodel::draw_weapon(
            crate::viewmodel::Pose {
                slot,
                support: if sliding { 0.0 } else { 1.0 - sprint },
                reload_ticks: world.hud[5],
                reserve: world.hud[10],
                flash: shot,
                swing: world.swing,
                tick: world.tick,
            },
            &mut pixel,
        );
        return;
    }
    let metal = |color: [u8; 3]| color.map(|c| c.saturating_add((35.0 * shot) as u8));
    for v in -6..7 {
        for u in -5_i32..7 {
            if u.abs() <= 4 || v >= 1 {
                pixel(
                    u,
                    v,
                    metal(if u < 0 { [130, 83, 68] } else { [183, 121, 89] }),
                );
            }
        }
    }
    if slot == 2 {
        for v in -33..-6 {
            let blade_width = ((v + 33) / 4).clamp(0, 3);
            for u in -blade_width..=blade_width {
                pixel(
                    u,
                    v,
                    if u <= 0 {
                        [245, 246, 241]
                    } else {
                        [161, 172, 178]
                    },
                );
            }
        }
        for v in -8..5 {
            for u in -2..=2 {
                pixel(u, v, if u == -2 { [43, 45, 49] } else { [19, 19, 23] });
            }
        }
    } else {
        let muzzle = match slot {
            3 => -35,
            1 => -29,
            _ => -21,
        };
        let barrel_width = match slot {
            3 => 4,
            1 => 5,
            _ => 3,
        };
        for v in muzzle..-3 {
            for u in -barrel_width..=barrel_width {
                pixel(
                    u,
                    v,
                    metal(if u < 0 { [109, 125, 140] } else { [52, 62, 77] }),
                );
            }
        }
        if slot == 3 {
            for v in -17..1 {
                for u in 4..8 {
                    pixel(
                        u,
                        v,
                        metal(if (v + 17) % 4 == 0 {
                            [92, 102, 112]
                        } else {
                            [44, 53, 63]
                        }),
                    );
                }
            }
            for u in -2..=2 {
                pixel(u, muzzle + 4, [121, 203, 156]);
            }
            if shot > 0.15 {
                pixel(10 + i32::from(world.tick % 4), -16, [210, 159, 65]);
            }
        }
        if shot > 0.35 {
            let spread: i32 = if slot == 1 { 7 } else { 4 };
            let flare = i32::from(world.tick % 3) - 1;
            for v in -spread..=spread {
                for u in -spread..=spread {
                    if u.abs() + v.abs() <= spread && (u.abs() <= 1 || v.abs() <= 2) {
                        let color = if u.abs() + v.abs() < 3 {
                            [255, 250, 218]
                        } else {
                            [255, 162, 55]
                        };
                        pixel(u + flare, muzzle - spread + v, color);
                    }
                }
            }
        }
    }
}

fn weapon(world: &World<'_>, width: usize, view: usize, rgb: &mut [u8], effects: bool) {
    let weapon = world.hud[1];
    let base = match weapon {
        0 => b'p',
        1 => b'g',
        _ => b'm',
    };
    let w = width / if weapon == 1 { 6 } else { 8 };
    let h = view / 4;
    let offset = if world.hud[5] != 0 || world.switching != 0 {
        h / 3
    } else if world.flash != 0 || world.swing != 0 {
        h / 8
    } else {
        usize::from(world.bob / 8)
    };
    let x0 = (width - w) / 2;
    let y0 = view - h + offset;
    for y in y0..view {
        for x in 0..w {
            let u = 16 * x / w;
            let v = 16 * (y - y0) / h;
            let silhouette = if weapon == 2 {
                (3..13).contains(&u) && (v >= 3 || u > 5)
            } else {
                (6..10).contains(&u) || (v >= 5 && (3..13).contains(&u))
            };
            if silhouette {
                put(
                    rgb,
                    width,
                    x0 + x,
                    y,
                    materials::pixel(base, 8, u, v, effects),
                );
            }
        }
    }
    if effects && world.flash >= 5 {
        let y = y0.saturating_sub(2);
        for dx in 0..5 {
            put(rgb, width, width / 2 + dx - 2, y, [251, 178, 63]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bridge::{Layout, tests::fixture};

    #[test]
    fn frontal_wall_has_constant_perpendicular_depth_and_door_occludes() {
        let (descriptor, mut tape) = fixture();
        let layout = Layout::decode(&descriptor, &tape).unwrap();
        for slope in [-0.5, 0.0, 0.5] {
            let world = layout.snapshot(&tape).unwrap();
            let hit = cast(&world, (2.5, 2.5), (1.0, slope)).unwrap();
            assert!((hit.depth - 2.5).abs() < 1e-12);
        }
        tape[100 + 6 * (2 * 7 + 3)] = b'D';
        let world = layout.snapshot(&tape).unwrap();
        assert_eq!(cast(&world, (2.5, 2.5), (1.0, 0.0)).unwrap().material, b'D');
        assert_eq!(cast(&world, (3.0, 2.5), (-1.0, 0.0)).unwrap().depth, 2.0);
        assert!(cast(&world, (2.5, 2.5), (0.0, 0.0)).is_none());
        assert!(cast(&world, (f64::MAX, 2.5), (1.0, 0.0)).is_none());
    }

    #[test]
    fn raster_is_deterministic_and_keeps_world_immutable() {
        let (descriptor, tape) = fixture();
        let original = tape.clone();
        let layout = Layout::decode(&descriptor, &tape).unwrap();
        let world = layout.snapshot(&tape).unwrap();
        let mut pixels = Vec::new();
        let mut renderer = Renderer::default();
        let lens = Lens::new((320, 200), 160, 90.0).unwrap();
        let options = Options {
            minimap: true,
            effects: true,
            monochrome: false,
        };
        renderer.draw(&world, lens, options, &mut pixels, |_| None);
        assert_eq!(pixels.len(), 320 * 200 * 3);
        let first = pixels.clone();
        renderer.draw(&world, lens, options, &mut pixels, |_| None);
        assert_eq!(pixels, first);
        assert_eq!(tape, original);
        assert!(Lens::new((320, 200), 321, 90.0).is_err());
        assert_eq!(step_fov(90.0, true), 100.0);
        assert_eq!(step_fov(90.0, false), 75.0);
        assert_eq!(step_fov(110.0, true), 110.0);
    }

    #[test]
    fn solid_depth_occludes_a_farther_sprite() {
        let lens = Lens::new((320, 200), 160, 90.0).unwrap();
        let mut renderer = Renderer {
            depths: vec![2.0; 160],
            ..Renderer::default()
        };
        let mut pixels = vec![0; 320 * 200 * 3];
        let enemy = Sprite {
            body: None,
            pose: EnemyPose::default(),
            depth: 3.0,
            side: 0.0,
            material: b'E',
            phase: 0,
        };
        Renderer::sprite(
            &renderer.depths,
            &mut [],
            enemy,
            lens,
            94.0,
            0.75,
            188,
            &mut pixels,
            false,
        );
        assert!(pixels.iter().all(|&value| value == 0));
        renderer.depths.fill(4.0);
        Renderer::sprite(
            &renderer.depths,
            &mut [],
            enemy,
            lens,
            94.0,
            0.75,
            188,
            &mut pixels,
            false,
        );
        assert!(pixels.iter().any(|&value| value != 0));
    }
}

#[cfg(test)]
mod stance_tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn stance_interpolates_by_time_without_delaying_jump() {
        let start = Instant::now();
        let mut camera = StanceCamera::default();
        assert_eq!(camera.sample(0, 12, 0, false, start), 12.0);
        assert_eq!(camera.sample(0, 7, 0, false, start), 12.0);
        let midway = start + Duration::from_millis(40);
        assert_eq!(camera.sample(0, 11, 4, false, midway), 13.5);
        assert_eq!(
            camera.sample(0, 11, 4, false, start + Duration::from_millis(80)),
            11.0
        );
    }

    #[test]
    fn reversing_stance_is_continuous_and_level_change_resets() {
        let start = Instant::now();
        let mut camera = StanceCamera::default();
        camera.sample(0, 12, 0, false, start);
        camera.sample(0, 7, 0, false, start);
        let midway = start + Duration::from_millis(40);
        assert_eq!(camera.sample(0, 12, 0, false, midway), 9.5);
        assert_eq!(camera.sample(1, 7, 0, false, midway), 7.0);
        assert_eq!(camera.sample(1, 12, 0, true, midway), 12.0);
    }
}

#[cfg(test)]
mod planar_camera_tests {
    use super::*;

    fn sample(x: u16, y: u16, tick: u16, level: u8) -> PlanarSample {
        PlanarSample { x, y, tick, level }
    }

    #[test]
    fn interpolates_one_tick_with_wrap_and_clamps_to_authorized_endpoint() {
        let now = Instant::now();
        let mut camera = PlanarCamera::default();
        camera.update(sample(47, 47, u16::MAX, 0), false, now);
        camera.update(sample(48, 47, 0, 0), false, now);
        assert_eq!(camera.position(now), Some((47.0 / 16.0, 47.0 / 16.0)));
        let midway = camera.position(now + Duration::from_millis(8)).unwrap();
        assert!(midway.0 > 47.0 / 16.0 && midway.0 < 3.0);
        assert_eq!(
            camera.position(now + Duration::from_millis(30)),
            Some((3.0, 47.0 / 16.0))
        );
    }

    #[test]
    fn skips_corner_shortcuts_gaps_level_changes_and_pause() {
        let now = Instant::now();
        let mut camera = PlanarCamera::default();
        camera.update(sample(47, 47, 0, 0), false, now);
        camera.update(sample(48, 48, 1, 0), false, now);
        assert_eq!(camera.position(now), None);
        camera.update(sample(49, 48, 3, 0), false, now);
        assert_eq!(camera.position(now), None);
        camera.update(sample(50, 48, 4, 1), false, now);
        assert_eq!(camera.position(now), None);
        camera.update(sample(51, 48, 5, 1), false, now);
        assert!(camera.position(now).is_some());
        camera.update(sample(51, 48, 5, 1), true, now);
        assert_eq!(camera.position(now), None);
    }
}

#[cfg(test)]
mod enemy_motion_tests {
    use super::*;

    fn actor(x: u8, y: u8) -> Actor {
        Actor {
            x,
            y,
            hp: 1,
            kind: b'E',
            ..Actor::default()
        }
    }

    #[test]
    fn settle_stays_inside_authorized_tile_and_uses_elapsed_time() {
        let now = Instant::now();
        let mut track = EnemyTrack::default();
        track.observe(actor(2, 3), false, true, now);
        track.observe(actor(3, 3), true, true, now);
        let start = track.position(now);
        assert!(start.0 - enemy_width(b'E') / 2.0 >= 3.0);
        let later = now + Duration::from_millis(60);
        track.observe(actor(3, 3), true, true, later);
        assert!(track.position(later).0 > start.0 && track.position(later).0 < 3.5);
        assert_eq!(track.position(now + Duration::from_millis(120)), (3.5, 3.5));
    }

    #[test]
    fn snaps_on_obstacles_discontinuities_long_steps_and_death() {
        let now = Instant::now();
        let mut track = EnemyTrack::default();
        track.observe(actor(2, 3), false, true, now);
        for (next, continuous, clear) in [
            (actor(3, 3), true, false),
            (actor(4, 3), false, true),
            (actor(6, 3), true, true),
            (actor(7, 4), true, true),
            (
                Actor {
                    hp: 0,
                    ..actor(8, 4)
                },
                true,
                true,
            ),
        ] {
            track.observe(next, continuous, clear, now);
            assert_eq!(track.position(now), center(next));
        }
    }
}

#[cfg(test)]
mod weapon_motion_tests {
    use super::*;

    #[test]
    fn mouse_sway_is_bounded_and_sampling_does_not_accumulate() {
        let start = Instant::now();
        let mut motion = WeaponMotion::default();
        motion.push(1000.0, -1000.0, start);
        assert_eq!(motion.sample(start), (-8.0, 6.0));
        let later = start + Duration::from_millis(100);
        let settled = motion.sample(later);
        assert!(settled.0 > -2.0 && settled.1 < 2.0);
        assert_eq!(settled, motion.sample(later));
        motion.push(f32::NAN, 0.0, later);
        assert_eq!(settled, motion.sample(later));
    }

    #[test]
    fn vibration_is_optional_bounded_and_follows_the_simulation_tick() {
        assert_eq!(weapon_vibration(0, 1.0, 0.0), 0.0);
        assert_eq!(weapon_vibration(0, 1.0, 1.0), 2.0);
        assert_eq!(weapon_vibration(1, 1.0, 1.0), -2.0);
        assert_eq!(weapon_vibration(1, 0.0, 1.0), 0.0);
    }
}

#[cfg(test)]
mod enemy_pose_tests {
    use super::*;

    #[test]
    fn movement_uses_simulation_timer_and_stays_in_bounds() {
        let actor = Actor {
            phase: 1,
            timer: 8,
            ..Actor::default()
        };
        let pose = EnemyPose::from_actor(actor);
        let opposite = EnemyPose::from_actor(Actor { timer: 3, ..actor });
        assert!(pose.stride > 0.0 && opposite.stride < 0.0);
        assert!(!pose.visible(0.0, 0.95));
        assert!(!pose.visible(0.99, 0.95));
        assert_eq!(
            EnemyPose::from_actor(Actor { timer: 0, ..actor }).stride,
            0.0
        );
    }
}
