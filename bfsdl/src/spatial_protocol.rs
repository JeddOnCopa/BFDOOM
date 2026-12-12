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

pub const SPATIAL_TICK: &[u8] = b"BFS\x01\x04";

pub fn is_host_request(bytes: &[u8]) -> bool {
    matches!(bytes, FIREARM_QUERY | SPATIAL_TICK)
}

#[derive(Default)]
pub struct SpatialActors {
    level: Option<u8>,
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
    pub fn tick(&mut self, world: &crate::bridge::World<'_>) {
        let level = world.hud[7];
        if self.level.replace(level) != Some(level) {
            self.bodies.fill(None);
        }
        for (slot, actor) in self.bodies.iter_mut().zip(world.actors) {
            if actor.hp == 0 {
                continue;
            }
            let goal = actor_body(actor);
            let body = slot.get_or_insert(goal);
            let step = |target: i32, current: i32| (target - current).clamp(-18, 18) as i16;
            body.advance(
                step(goal.center.x, body.center.x),
                step(goal.center.y, body.center.y),
                |x, y| crate::native::surface_height(world.tile(x, y)).is_some(),
            );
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
            FIREARM_QUERY => firearm_reply(world, self),
            _ => unreachable!("only recognized requests are serviced"),
        }
    }
}

fn firearm_reply(world: &crate::bridge::World<'_>, actors: &SpatialActors) -> u8 {
    use crate::spatial::TILE;

    let start = [
        i32::from(world.x) * 16,
        i32::from(world.y) * 16,
        i32::from(world.eye) * 16,
    ];
    let range = 72 * TILE;
    let (fx, fy) = crate::native::aim_vector(world.yaw);
    let end = [
        start[0] + (fx * f64::from(range)).round() as i32,
        start[1] + (fy * f64::from(range)).round() as i32,
        start[2] + (i32::from(world.pitch) - 8) * (range / 8),
    ];
    let bodies = world
        .actors
        .iter()
        .enumerate()
        .filter(|(_, actor)| actor.hp > 0)
        .map(|(index, _)| (index as u8 + 1, actors.body(index, world)));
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
    spatial::query_hit(start, end, bodies, obstacles).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spatial::Point;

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
}
