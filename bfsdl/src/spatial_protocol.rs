//! Kinetic spatial request/reply wire format, separate from legacy BFN v1.

use crate::spatial::{self, Body};
use std::io;

const MAGIC: &[u8; 4] = b"BFS\x01";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    Move { id: u8, dx: i16, dy: i16 },
    Hit { start: [i32; 3], end: [i32; 3] },
}

impl Request {
    pub fn decode(bytes: &[u8]) -> io::Result<Self> {
        let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid BFS v1 request");
        let Some(payload) = bytes.strip_prefix(MAGIC) else {
            return Err(invalid());
        };
        match payload {
            [1, id, x0, x1, y0, y1] if *id != 0 => {
                let dx = i16::from_le_bytes([*x0, *x1]);
                let dy = i16::from_le_bytes([*y0, *y1]);
                if dx.unsigned_abs() > spatial::TILE as u16
                    || dy.unsigned_abs() > spatial::TILE as u16
                {
                    return Err(invalid());
                }
                Ok(Self::Move { id: *id, dx, dy })
            }
            [2, data @ ..] if data.len() == 12 => {
                let coordinate = |at| i32::from(i16::from_le_bytes([data[at], data[at + 1]]));
                Ok(Self::Hit {
                    start: [coordinate(0), coordinate(2), coordinate(4)],
                    end: [coordinate(6), coordinate(8), coordinate(10)],
                })
            }
            _ => Err(invalid()),
        }
    }
}

/// One stable ID per slot. ID zero is reserved for a miss.
/// The caller owns level lifecycle and constructs obstacle volumes.
pub fn dispatch(
    request: Request,
    bodies: &mut [Option<Body>],
    blocked: impl Fn(i32, i32) -> bool,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> io::Result<u8> {
    match request {
        Request::Move { id, dx, dy } => {
            let body = id
                .checked_sub(1)
                .and_then(|index| bodies.get_mut(usize::from(index)))
                .and_then(Option::as_mut)
                .ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "unknown spatial entity")
                })?;
            let start = body.center;
            body.advance(dx, dy, blocked);
            Ok(u8::from(body.center.x != start.x) | (u8::from(body.center.y != start.y) << 1))
        }
        Request::Hit { start, end } => {
            let entities = (1..=u8::MAX)
                .zip(bodies.iter().copied())
                .filter_map(|(id, body)| body.map(|body| (id, body)));
            Ok(spatial::query_hit(start, end, entities, obstacles).unwrap_or(0))
        }
    }
}

/// A firearm query whose origin, aim and actor slots are read from the
/// borrowed tape at the exact command boundary.
pub const FIREARM_QUERY: &[u8] = b"BFS\x01\x03";

pub const KNIFE_QUERY: &[u8] = b"BFS\x01\x07";

pub const SPATIAL_TICK: &[u8] = b"BFS\x01\x04";

pub fn is_host_request(bytes: &[u8]) -> bool {
    matches!(
        bytes,
        FIREARM_QUERY
            | KNIFE_QUERY
            | SPATIAL_TICK
            | [b'B', b'F', b'S', 1, 4, _, _]
            | [b'B', b'F', b'S', 1, 4, _, _, _]
            | [b'B', b'F', b'S', 1, 8, _, _]
            | [b'B', b'F', b'S', 1, 5, _]
            | [b'B', b'F', b'S', 1, 6, _, _, _, _]
    )
}

#[derive(Clone, Copy)]
struct SpreadProfile {
    rest: u8,
    impulse: u8,
    recovery: u8,
}

const SPREAD: [SpreadProfile; 4] = [
    SpreadProfile {
        rest: 5,
        impulse: 8,
        recovery: 2,
    },
    SpreadProfile {
        rest: 26,
        impulse: 12,
        recovery: 3,
    },
    SpreadProfile {
        rest: 0,
        impulse: 0,
        recovery: 1,
    },
    SpreadProfile {
        rest: 4,
        impulse: 9,
        recovery: 1,
    },
];

#[derive(Default)]
pub(crate) struct Precision {
    last: Option<(u8, u16, u16, u16)>,
    motion: u8,
    bloom: [u8; 4],
    serial: u32,
}

impl Precision {
    pub(crate) fn tick(&mut self, level: u8, tick: u16, x: u16, y: u16) {
        if let Some((previous_level, previous_tick, px, py)) = self.last {
            if level != previous_level {
                *self = Self::default();
            } else {
                let elapsed = tick.wrapping_sub(previous_tick);
                if elapsed == 0 {
                    return;
                }
                let distance = u32::from(x.abs_diff(px)) + u32::from(y.abs_diff(py));
                let target = (distance * 5 / u32::from(elapsed)).min(15) as u8;
                let change = elapsed.saturating_mul(3).min(15) as u8;
                self.motion = target.clamp(
                    self.motion.saturating_sub(change),
                    self.motion.saturating_add(change),
                );
                for (bloom, profile) in self.bloom.iter_mut().zip(SPREAD) {
                    *bloom = bloom.saturating_sub(
                        elapsed.saturating_mul(u16::from(profile.recovery)).min(255) as u8,
                    );
                }
            }
        }
        self.last = Some((level, tick, x, y));
    }

    pub(crate) fn radius(
        &self,
        slot: usize,
        airborne: bool,
        sliding: bool,
        crouched: bool,
        ads: bool,
    ) -> u8 {
        let base = SPREAD[slot].rest.saturating_add(self.bloom[slot]);
        let penalty = self.motion + 8 * u8::from(airborne) + 6 * u8::from(sliding);
        let radius = (base + penalty).saturating_sub(3 * u8::from(crouched));
        if ads {
            radius / 2
        } else {
            radius
        }
    }

    pub(crate) fn fire(&mut self, slot: usize, radius: u8) -> (i32, i32) {
        self.serial = self.serial.wrapping_add(1);
        self.bloom[slot] = self.bloom[slot]
            .saturating_add(SPREAD[slot].impulse)
            .min(36);
        // Fixed integer sequence. The distribution is a virtual ellipse in view space.
        let state = self.serial.wrapping_mul(0x9e37_79b9) ^ (slot as u32).wrapping_mul(0x85eb_ca6b);
        let state = (state ^ (state >> 16)).wrapping_mul(0x7feb_352d);
        let mut x = (state & 255) as i32 - 128;
        let mut y = ((state >> 24) & 255) as i32 - 128;
        if x * x + y * y > 128 * 128 {
            x /= 2;
            y /= 2;
        }
        let radius = i32::from(radius);
        (radius * x / 128, radius * y / 64)
    }
}

#[derive(Default)]
pub struct SpatialActors {
    level: Option<u8>,
    pub sprint_visual: f64,
    pub sliding: bool,
    pub ads_visual: f64,
    rifle_recoil: u8,
    gunplay_preview: bool,
    intelligence_preview: bool,
    navigation: [crate::navigation::Navigator; crate::bridge::MAX_ACTORS],
    precision_ads: bool,
    precision: Precision,
    pub extended_knife: bool,
    bodies: [Option<Body>; crate::bridge::MAX_ACTORS],
}

fn actor_body(actor: crate::bridge::Actor) -> Body {
    use crate::spatial::{Point, TILE};
    let (width, height) = crate::native::enemy_dimensions(actor.kind);
    Body {
        center: Point {
            x: i32::from(actor.x) * TILE + TILE / 2,
            y: i32::from(actor.y) * TILE + TILE / 2,
        },
        half_width: (width * f64::from(TILE) / 2.0).round() as u8,
        height: (height * f64::from(TILE)).round() as u16,
    }
}

impl SpatialActors {
    pub fn enable_combat_intelligence(&mut self, enabled: bool) {
        self.intelligence_preview = enabled;
    }

    pub fn confirmed_hit(&mut self, index: usize, world: &crate::bridge::World<'_>) {
        if self.intelligence_preview
            && world.precise_vertical
            && self.level == Some(world.hud[7])
            && world.actors[index].hp > 0
            && world.actors[index].kind == b'E'
        {
            self.navigation[index].alert(player_body(world.x, world.y).center);
        }
    }

    pub fn enable_gunplay_preview(&mut self, enabled: bool) {
        self.gunplay_preview = enabled;
    }

    pub fn gunplay_reticle(&self, world: &crate::bridge::World<'_>) -> Option<u8> {
        (self.gunplay_preview && world.precise_vertical).then(|| {
            self.precision.radius(
                usize::from(world.hud[1]),
                world.vertical_position > 0,
                self.sliding,
                world.spatial_eye().saturating_sub(world.vertical_position) < 192,
                self.precision_ads,
            )
        })
    }

    fn firearm(&mut self, world: &crate::bridge::World<'_>, legacy: (i32, i32)) -> u8 {
        let offsets = match self.gunplay_reticle(world) {
            Some(radius) => self.precision.fire(usize::from(world.hud[1]), radius),
            None => legacy,
        };
        attack_reply(world, self, false, offsets)
    }

    pub fn rifle_recoil(&self) -> f64 {
        f64::from(self.rifle_recoil) / 16.0
    }

    pub fn tick(&mut self, world: &crate::bridge::World<'_>) {
        if self.gunplay_preview && world.precise_vertical {
            self.precision
                .tick(world.hud[7], world.tick, world.x, world.y);
        }
        if world.tick % 2 == 0 {
            self.rifle_recoil = self.rifle_recoil.saturating_sub(1);
        }
        let level = world.hud[7];
        if self.level.replace(level) != Some(level) {
            self.bodies.fill(None);
            self.navigation = Default::default();
        }
        let player = player_body(world.x, world.y);
        for index in 0..self.bodies.len() {
            let actor = world.actors[index];
            if actor.hp == 0 {
                if self.intelligence_preview {
                    self.navigation[index].mark_dead();
                }
                continue;
            }
            let goal = actor_body(actor);
            let mut body = self.bodies[index].unwrap_or(goal);
            let obstacle = |x, y| crate::native::surface_height(world.tile(x, y)).is_some();
            let (target, limit) =
                if self.intelligence_preview && world.precise_vertical && actor.kind == b'E' {
                    let to_cells = |value: i32| f64::from(value) / f64::from(TILE);
                    let origin = (to_cells(body.center.x), to_cells(body.center.y));
                    let ray = (
                        to_cells(player.center.x - body.center.x),
                        to_cells(player.center.y - body.center.y),
                    );
                    let visible = ray != (0.0, 0.0)
                        && crate::native::cast(world, origin, ray)
                            .is_none_or(|hit| hit.depth >= 1.0);
                    self.navigation[index].destination(
                        body.center,
                        player.center,
                        goal.center,
                        actor.hp,
                        actor.phase == 2 && actor.timer != 0,
                        &|x, y| !obstacle(x, y),
                        visible,
                    )
                } else {
                    (goal.center, 18)
                };
            // The preview uses an L1 cap so a diagonal cannot exceed the configured speed.
            let (dx, dy) = (target.x - body.center.x, target.y - body.center.y);
            let step = |delta: i32| delta.clamp(-i32::from(limit), i32::from(limit)) as i16;
            let sx = step(dx);
            let sy = if limit == 18 {
                step(dy)
            } else {
                let remaining = limit - sx.abs();
                step(dy).clamp(-remaining, remaining)
            };
            let previous = body.center;
            body.advance_with(sx, sy, |candidate| {
                candidate.fits(&|x, y| crate::native::surface_height(world.tile(x, y)).is_some())
                    && !spatial::footprint_overlaps(candidate, player)
                    && !world.actors.iter().enumerate().any(|(other, actor)| {
                        other != index
                            && actor.hp != 0
                            && spatial::footprint_overlaps(candidate, self.body(other, world))
                    })
            });
            if limit != 18 && target != previous && body.center == previous {
                self.navigation[index].blocked();
            }
            self.bodies[index] = Some(body);
        }
    }

    fn body(&self, index: usize, world: &crate::bridge::World<'_>) -> Body {
        if self.level == Some(world.hud[7]) {
            if let Some(body) = self.bodies[index] {
                return body;
            }
        }
        actor_body(world.actors[index])
    }

    pub fn positions(
        &self,
        world: &crate::bridge::World<'_>,
    ) -> [(f64, f64); crate::bridge::MAX_ACTORS] {
        std::array::from_fn(|index| {
            let center = self.body(index, world).center;
            let scale = f64::from(spatial::TILE);
            (f64::from(center.x) / scale, f64::from(center.y) / scale)
        })
    }

    pub fn active(&self) -> bool {
        self.level.is_some()
    }

    pub fn service(&mut self, request: &[u8], world: &crate::bridge::World<'_>) -> u8 {
        match request {
            SPATIAL_TICK => {
                self.tick(world);
                0
            }
            [b'B', b'F', b'S', 1, 4, active, recovery, tail @ ..] => {
                self.precision_ads = tail.first() == Some(&1);
                let aim = f64::from(u8::from(self.precision_ads));
                self.ads_visual += (aim - self.ads_visual).clamp(-0.16, 0.16);
                self.sliding = *active == 2;
                let transition = if *active != 0 {
                    1.0
                } else {
                    f64::from(*recovery) / 9.0
                };
                let difference = transition.min(1.0) - self.sprint_visual;
                self.sprint_visual += difference.clamp(-0.24, 0.24);
                if *active == 0 && *recovery == 0 {
                    self.sprint_visual = 0.0;
                }
                self.tick(world);
                0
            }
            FIREARM_QUERY => self.firearm(world, (0, 0)),
            KNIFE_QUERY => attack_reply(world, self, true, (0, 0)),
            [b'B', b'F', b'S', 1, 8, serial, ads] if world.hud[1] == 3 => {
                let offsets = rifle_offsets(*serial, self.rifle_recoil, *ads == 1);
                self.rifle_recoil = self.rifle_recoil.saturating_add(5).min(16);
                self.firearm(world, offsets)
            }
            [b'B', b'F', b'S', 1, 8, _, _] => 0,
            [b'B', b'F', b'S', 1, 5, id] => self.contact_side(*id, world),
            [b'B', b'F', b'S', 1, 6, x0, x1, y0, y1] => {
                let player = player_body(
                    u16::from_le_bytes([*x0, *x1]),
                    u16::from_le_bytes([*y0, *y1]),
                );
                let clear = player.fits(&|x, y| matches!(world.tile(x, y), b'#' | b'D'))
                    && !world.actors.iter().enumerate().any(|(index, actor)| {
                        actor.hp != 0
                            && spatial::footprint_overlaps(player, self.body(index, world))
                    });
                u8::from(!clear)
            }
            _ => unreachable!("only recognized requests are serviced"),
        }
    }
    fn contact_side(&self, id: u8, world: &crate::bridge::World<'_>) -> u8 {
        let Some(index) = id
            .checked_sub(1)
            .map(usize::from)
            .filter(|&index| index < world.actors.len())
        else {
            return 0;
        };
        if world.actors[index].hp == 0 {
            return 0;
        }
        let player = player_body(world.x, world.y).center;
        let enemy = self.body(index, world).center;
        let (dx, dy) = (enemy.x - player.x, enemy.y - player.y);
        if dx * dx + dy * dy > spatial::TILE * spatial::TILE {
            return 0;
        }
        let origin = (f64::from(player.x) / 256.0, f64::from(player.y) / 256.0);
        let ray = (f64::from(dx) / 256.0, f64::from(dy) / 256.0);
        if crate::native::cast(world, origin, ray).is_some_and(|hit| hit.depth < 1.0) {
            return 0;
        }
        let (fx, fy) = crate::native::aim_vector(world.yaw);
        let fwd = f64::from(dx) * fx + f64::from(dy) * fy;
        let side = f64::from(dy) * fx - f64::from(dx) * fy;
        if fwd.abs() >= side.abs() {
            if fwd >= 0.0 {
                1
            } else {
                3
            }
        } else if side >= 0.0 {
            2
        } else {
            4
        }
    }
}

fn player_body(x: u16, y: u16) -> Body {
    Body {
        center: spatial::Point {
            x: i32::from(x) * 16,
            y: i32::from(y) * 16,
        },
        half_width: 32,
        height: 256,
    }
}

pub(crate) fn silhouette_volumes(body: Body) -> [[(i64, i64); 3]; 3] {
    let width = i64::from(body.half_width);
    let height = i64::from(body.height);
    // Lower body, torso and head. Use a single lower volume to tolerate leg animation.
    [(70, 0, 32), (84, 32, 74), (46, 74, 100)].map(|(scale, bottom, top)| {
        let reach = (width * scale / 100).max(1);
        let (x, y) = (i64::from(body.center.x), i64::from(body.center.y));
        [
            (x - reach, x + reach),
            (y - reach, y + reach),
            (height * bottom / 100, height * top / 100),
        ]
    })
}

pub(crate) fn render_hitboxes(
    actor: crate::bridge::Actor,
    (x, y): (f64, f64),
) -> [[(i64, i64); 3]; 3] {
    let mut body = actor_body(actor);
    body.center = spatial::Point {
        x: (x * 256.0).round() as i32,
        y: (y * 256.0).round() as i32,
    };
    silhouette_volumes(body)
}

fn rifle_offsets(serial: u8, recoil: u8, ads: bool) -> (i32, i32) {
    const PATTERN: [i32; 8] = [-2, 1, -1, 2, 0, 1, -2, 0];
    let scale = if ads { 1 } else { 2 };
    let lateral = PATTERN[usize::from(serial) % PATTERN.len()] * scale;
    (lateral, i32::from(recoil) * scale)
}

#[derive(Clone, Copy)]
struct WeaponDefinition {
    legacy_range: i32,
    genesis_range: i32,
    falloff: Option<[i32; 2]>,
}

const TILE: i32 = spatial::TILE;
const EXTENDED_KNIFE: i32 = TILE;
const WEAPONS: [WeaponDefinition; 4] = [
    WeaponDefinition {
        legacy_range: 72 * TILE,
        genesis_range: 12 * TILE,
        falloff: None,
    },
    WeaponDefinition {
        legacy_range: 72 * TILE,
        genesis_range: 7 * TILE,
        falloff: Some([3 * TILE, 5 * TILE]),
    },
    WeaponDefinition {
        legacy_range: TILE / 2,
        genesis_range: 3 * TILE / 4,
        falloff: None,
    },
    WeaponDefinition {
        legacy_range: 72 * TILE,
        genesis_range: 20 * TILE,
        falloff: None,
    },
];

impl WeaponDefinition {
    fn distance_band(self, distance: spatial::Fraction) -> u8 {
        self.falloff.map_or(0, |limits| {
            limits
                .into_iter()
                .filter(|&limit| !distance.within(self.genesis_range, limit))
                .count() as u8
        })
    }
}

pub(crate) fn attack_endpoint(
    start: [i32; 3],
    (yaw, pitch): (u8, u8),
    range: i32,
    (side, rise): (i32, i32),
) -> [i32; 3] {
    let (fx, fy) = crate::native::aim_vector(yaw);
    [
        start[0] + (fx * f64::from(range) - fy * f64::from(side * range / 256)).round() as i32,
        start[1] + (fy * f64::from(range) + fx * f64::from(side * range / 256)).round() as i32,
        start[2] + (i32::from(pitch) - 8) * (range / 8) + rise * range / 512,
    ]
}

pub(crate) fn native_range(slot: usize) -> i32 {
    WEAPONS[slot].genesis_range
}

pub(crate) fn native_distance_band(slot: usize, distance: spatial::Fraction) -> u8 {
    WEAPONS[slot].distance_band(distance)
}

fn attack_reply(
    world: &crate::bridge::World<'_>,
    actors: &SpatialActors,
    knife: bool,
    (side, rise): (i32, i32),
) -> u8 {
    let start = [
        i32::from(world.x) * 16,
        i32::from(world.y) * 16,
        i32::from(world.spatial_eye()),
    ];
    let slot = if knife { 2 } else { usize::from(world.hud[1]) };
    let definition = WEAPONS[slot];
    let range = match (world.precise_vertical, knife && actors.extended_knife) {
        (true, true) => EXTENDED_KNIFE,
        (true, false) => definition.genesis_range,
        (false, _) => definition.legacy_range,
    };
    let end = attack_endpoint(start, (world.yaw, world.pitch), range, (side, rise));
    let bodies = world
        .actors
        .iter()
        .enumerate()
        .filter(|(_, actor)| actor.hp > 0)
        .flat_map(|(index, _)| {
            silhouette_volumes(actors.body(index, world)).map(|volume| (index as u8 + 1, volume))
        });
    let (width, height) = world.dimensions();
    let obstacles = (0..width as i32).flat_map(|x| {
        (0..height as i32).filter_map(move |y| {
            let material = world.tile(x, y);
            crate::native::surface_height(material).map(|height| {
                let tile = i64::from(TILE);
                let (x, y) = (i64::from(x) * tile, i64::from(y) * tile);
                [
                    (x, x + tile),
                    (y, y + tile),
                    (0, (height * tile as f64).round() as i64),
                ]
            })
        })
    });
    spatial::query_volume_entry(start, end, bodies, obstacles).map_or(0, |(id, distance)| {
        if world.precise_vertical {
            id | (definition.distance_band(distance) << 4)
        } else {
            id
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::Point;

    #[test]
    fn experimental_dispersion_is_bounded_and_recovers_per_simulation_tick() {
        let shoot = |cadence: u16| {
            let mut p = Precision::default();
            let mut samples = Vec::new();
            p.tick(1, 0, 32, 64);
            for tick in 1..=80 {
                p.tick(1, tick, 32 + tick.min(12), 64);
                if tick % cadence == 0 {
                    let _ = p.radius(3, false, false, false, false);
                }
                if tick <= 12 {
                    let r = p.radius(3, false, false, false, false);
                    let (x, y) = p.fire(3, r);
                    assert!(x.abs() <= i32::from(r));
                    assert!(y.abs() <= 2 * i32::from(r));
                    let r = i32::from(r);
                    assert!(4 * x * x + y * y <= 4 * r * r);
                    samples.push((x, y));
                }
            }
            assert_eq!(p.radius(3, false, false, false, false), SPREAD[3].rest);
            assert!(
                p.radius(1, false, false, false, false) > p.radius(0, false, false, false, false)
            );
            p.tick(2, 81, 100, 100);
            assert_eq!(p.serial, 0);
            samples
        };
        assert_eq!(shoot(1), shoot(3));
    }

    #[test]
    fn decoded_requests_move_and_query_the_same_slot() {
        let mut bodies = [Some(Body {
            center: Point { x: 240, y: 128 },
            half_width: 32,
            height: 192,
        })];
        let request = Request::decode(b"BFS\x01\x01\x01\x20\x00\x00\x00").unwrap();
        assert_eq!(dispatch(request, &mut bodies, |_, _| false, []).unwrap(), 1);
        assert_eq!(bodies[0].unwrap().center.x, 272);
        let mut raw = b"BFS\x01\x02".to_vec();
        for coordinate in [300_i16, 128, 64, 310, 128, 64] {
            raw.extend(coordinate.to_le_bytes());
        }
        let request = Request::decode(&raw).unwrap();
        assert_eq!(dispatch(request, &mut bodies, |_, _| false, []).unwrap(), 1);
    }

    #[test]
    fn rejects_bad_versions_lengths_and_ids() {
        for bytes in [
            b"BFN\x01".as_slice(),
            b"BFS\x02\x01\x01\x00\x00\x00\x00",
            b"BFS\x01\x01\x01\x00\x00",
            b"BFS\x01\x01\x00\x00\x00\x00\x00",
            b"BFS\x01\x01\x01\x01\x01\x00\x00",
        ] {
            assert!(Request::decode(bytes).is_err());
        }
        assert!(dispatch(
            Request::Move {
                id: 2,
                dx: 1,
                dy: 0
            },
            &mut [None],
            |_, _| false,
            []
        )
        .is_err());
    }
    #[test]
    fn silhouette_rejects_shots_outside_head_and_torso() {
        let body = Body {
            center: Point { x: 512, y: 512 },
            half_width: 50,
            height: 200,
        };
        let hit = |y, z| {
            spatial::query_volumes(
                [300, y, z],
                [700, y, z],
                silhouette_volumes(body).map(|volume| (1, volume)),
                [],
            )
        };
        assert_eq!(hit(512, 180), Some(1));
        assert_eq!(hit(540, 180), None);
        assert_eq!(hit(540, 120), Some(1));
        assert_eq!(hit(556, 120), None);
        assert_eq!(hit(512, 200), None);
    }

    #[test]
    fn touching_footprints_allow_sliding_without_overlap() {
        let first = player_body(32, 32);
        let mut second = player_body(36, 32);
        assert!(!spatial::footprint_overlaps(first, second));
        second.center.x -= 1;
        assert!(spatial::footprint_overlaps(first, second));
    }
    #[test]
    fn rifle_pattern_repeats_and_ads_reduces_spread_and_rise() {
        let hip = rifle_offsets(3, 8, false);
        assert_eq!(hip, rifle_offsets(11, 8, false));
        let aimed = rifle_offsets(3, 8, true);
        assert_eq!(hip, (aimed.0 * 2, aimed.1 * 2));
    }
    #[test]
    fn shotgun_distance_bands_use_exact_impact_boundaries() {
        let spec = WEAPONS[1];
        for (x, expected) in [
            (768, Some(0)),
            (769, Some(1)),
            (1280, Some(1)),
            (1281, Some(2)),
            (1791, Some(2)),
            (1792, None),
        ] {
            let target = [(i64::from(x), i64::from(x + 8)), (0, 8), (0, 8)];
            let hit = spatial::query_volume_entry(
                [0, 1, 1],
                [spec.genesis_range, 1, 1],
                [(1, target)],
                [],
            );
            assert_eq!(
                hit.map(|(_, distance)| spec.distance_band(distance)),
                expected
            );
        }
    }
    #[test]
    fn genesis_knife_reach_selects_between_three_quarters_and_one_tile() {
        let (descriptor, tape) = crate::bridge::tests::fixture();
        let layout = crate::bridge::Layout::decode(&descriptor, &tape).unwrap();
        let mut world = layout.snapshot(&tape).unwrap();
        world.x = 40;
        world.y = 40;
        world.yaw = 0;
        world.pitch = 8;
        world.eye = 10;
        world.precise_vertical = true;
        world.hud[1] = 2;
        world.actors[0] = crate::bridge::Actor {
            x: 3,
            y: 2,
            hp: 1,
            kind: b'E',
            ..crate::bridge::Actor::default()
        };
        let mut actors = SpatialActors::default();
        assert_eq!(attack_reply(&world, &actors, true, (0, 0)), 0);
        actors.extended_knife = true;
        assert_eq!(attack_reply(&world, &actors, true, (0, 0)), 1);
    }
    #[test]
    fn hosted_weapon_geometry_respects_wall_and_door_tiles() {
        let (descriptor, mut tape) = crate::bridge::tests::fixture();
        let layout = crate::bridge::Layout::decode(&descriptor, &tape).unwrap();
        let door = 100 + 6 * (2 * 7 + 3);
        for solid in [0, b'D', b'#'] {
            tape[door] = solid;
            let mut world = layout.snapshot(&tape).unwrap();
            world.precise_vertical = true;
            world.actors[0] = crate::bridge::Actor {
                x: 4,
                y: 2,
                hp: 1,
                kind: b'E',
                ..crate::bridge::Actor::default()
            };
            assert_eq!(
                attack_reply(&world, &SpatialActors::default(), false, (0, 0)),
                u8::from(solid == 0)
            );
        }
    }
}
