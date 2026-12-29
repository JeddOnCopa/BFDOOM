//! Isolated fixed-step projectile simulation. World coordinates use 1/256 tile.
use crate::spatial::{segment_entry, Fraction};

pub type Position = [i32; 3];
pub type Volume = [(i64, i64); 3];
const MAX_COORDINATE: i32 = 1_000_000;
pub const MAX_PROJECTILES: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ActorId(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Umbral,
    Sima,
    Estrato,
    Mp5,
    Linde,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Health(pub u32);

impl Health {
    /// Health and damage are stored in hundredths of a virtual HP.
    pub fn apply(&mut self, damage: u32) -> u32 {
        let actual = damage.min(self.0);
        self.0 -= actual;
        actual
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shot {
    pub owner: ActorId,
    pub weapon: Weapon,
    pub attack: u64,
    pub origin: Position,
    pub velocity: Position,
    pub gravity: u16,
    pub lifetime: u16,
    pub range: u32,
    pub damage: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Flight {
    pub id: u64,
    pub shot: Shot,
    pub previous: Position,
    pub position: Position,
    pub velocity: Position,
    pub travelled: u32,
    remaining: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub id: ActorId,
    /// At the beginning of the tick. Motion is linear until the end of this tick.
    pub bounds: Volume,
    pub delta: [i16; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    Surface,
    Actor(ActorId),
    Expired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arrival {
    pub id: u64,
    pub shot: Shot,
    pub point: Position,
    /// Incoming direction at impact, independent of the owner's current position.
    pub incoming: Position,
    pub segment_start: Position,
    pub segment_end: Position,
    pub contact: Contact,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnError {
    InvalidShot,
    Saturated,
    ExhaustedIds,
}

pub struct Pool {
    flights: Vec<Flight>,
    capacity: usize,
    next_id: u64,
    rejected: u64,
}

impl Pool {
    pub fn new(capacity: usize) -> Result<Self, SpawnError> {
        if !(1..=MAX_PROJECTILES).contains(&capacity) {
            return Err(SpawnError::InvalidShot);
        }
        Ok(Self {
            flights: Vec::with_capacity(capacity),
            capacity,
            next_id: 0,
            rejected: 0,
        })
    }

    pub fn flights(&self) -> &[Flight] {
        &self.flights
    }

    pub fn rejected(&self) -> u64 {
        self.rejected
    }

    pub fn spawn(&mut self, shot: Shot) -> Result<u64, SpawnError> {
        let id = self.spawn_group(std::slice::from_ref(&shot))?;
        Ok(id)
    }

    /// Atomically enqueue all projectiles from one attack. Damage interpretation is
    /// supplied by the combat profile, outside the flight pool.
    pub fn spawn_group(&mut self, shots: &[Shot]) -> Result<u64, SpawnError> {
        let first = shots.first().ok_or(SpawnError::InvalidShot)?;
        if shots.iter().any(|shot| {
            !valid_shot(*shot)
                || (shot.owner, shot.weapon, shot.attack)
                    != (first.owner, first.weapon, first.attack)
        }) {
            return Err(SpawnError::InvalidShot);
        }
        if shots.len() > self.capacity - self.flights.len() {
            self.rejected = self.rejected.saturating_add(1);
            return Err(SpawnError::Saturated);
        }
        let first_id = self.next_id;
        self.next_id = first_id
            .checked_add(shots.len() as u64)
            .ok_or(SpawnError::ExhaustedIds)?;
        for (offset, &shot) in shots.iter().enumerate() {
            self.flights.push(Flight {
                id: first_id + offset as u64,
                shot,
                previous: shot.origin,
                position: shot.origin,
                velocity: shot.velocity,
                travelled: 0,
                remaining: shot.lifetime,
            });
        }
        Ok(first_id)
    }

    /// Call once per simulated tick. Emit terminal contacts once, in emission order.
    pub fn tick(
        &mut self,
        targets: &[Target],
        obstacles: &[Volume],
        mut emit: impl FnMut(Arrival),
    ) {
        self.flights.retain_mut(|flight| {
            let Some(arrival) = flight.advance(targets, obstacles) else {
                return true;
            };
            emit(arrival);
            false
        });
    }
}

fn valid_shot(shot: Shot) -> bool {
    shot.weapon != Weapon::Linde
        && valid_position(shot.origin)
        && shot.velocity != [0; 3]
        && shot.velocity.iter().all(|&v| (-4096..=4096).contains(&v))
        && (1..=4096).contains(&shot.lifetime)
        && (1..=1_000_000).contains(&shot.range)
        && shot.gravity <= 128
        && shot.damage != 0
}

fn valid_position(value: Position) -> bool {
    value
        .into_iter()
        .all(|v| (-MAX_COORDINATE..=MAX_COORDINATE).contains(&v))
}

impl Flight {
    fn advance(&mut self, targets: &[Target], obstacles: &[Volume]) -> Option<Arrival> {
        let start = self.position;
        let incoming = self.velocity;
        let squared = incoming
            .into_iter()
            .map(|v| i64::from(v).pow(2))
            .sum::<i64>();
        let root = squared.isqrt();
        let length = (root + i64::from(root * root < squared)) as u32;
        let budget = self.shot.range - self.travelled;
        let part = budget.min(length);
        let divisor = i64::from(length.max(1));
        let scale = |v| (i64::from(v) * i64::from(part) / divisor) as i32;
        let end = std::array::from_fn(|i| start[i] + scale(incoming[i]));
        let arrival = |point, contact| Arrival {
            id: self.id,
            shot: self.shot,
            point,
            incoming,
            segment_start: start,
            segment_end: end,
            contact,
        };
        if !valid_position(end) {
            return Some(arrival(start, Contact::Expired));
        }
        let mut hit = obstacles
            .iter()
            .filter_map(|&wall| segment_entry(start, end, wall))
            .min_by(|a, b| a.cmp(*b))
            .map(|time| (time, Contact::Surface));
        for target in targets.iter().filter(|target| target.id != self.shot.owner) {
            let relative_end = std::array::from_fn(|i| {
                end[i]
                    - if length == 0 {
                        i32::from(target.delta[i])
                    } else {
                        scale(i32::from(target.delta[i]))
                    }
            });
            let Some(time) = segment_entry(start, relative_end, target.bounds) else {
                continue;
            };
            if prefers(time, target.id, hit) {
                hit = Some((time, Contact::Actor(target.id)));
            }
        }
        if let Some((time, contact)) = hit {
            return Some(arrival(time.point(start, end), contact));
        }
        self.remaining -= 1;
        if self.remaining == 0 || part == budget {
            return Some(arrival(end, Contact::Expired));
        }
        self.previous = start;
        self.position = end;
        self.travelled += part;
        self.velocity[2] -= i32::from(self.shot.gravity);
        None
    }
}

fn prefers(time: Fraction, id: ActorId, current: Option<(Fraction, Contact)>) -> bool {
    current.is_none_or(|(earlier, contact)| {
        time.cmp(earlier).is_lt()
            || (time.cmp(earlier).is_eq() && matches!(contact, Contact::Actor(other) if id < other))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shot() -> Shot {
        Shot {
            owner: ActorId(7),
            weapon: Weapon::Mp5,
            attack: 19,
            origin: [0, 0, 115],
            velocity: [200, 0, 0],
            gravity: 0,
            lifetime: 5,
            range: 1000,
            damage: 19,
        }
    }

    #[test]
    fn travels_over_ticks_and_emits_one_impact_in_emission_order() {
        let mut pool = Pool::new(2).unwrap();
        assert_eq!(pool.spawn(shot()), Ok(0));
        assert_eq!(pool.spawn(shot()), Ok(1));
        assert_eq!(pool.spawn(shot()), Err(SpawnError::Saturated));
        assert_eq!(pool.rejected(), 1);
        let target = Target {
            id: ActorId(9),
            bounds: [(250, 300), (-20, 20), (0, 200)],
            delta: [0; 3],
        };
        pool.tick(&[target], &[], |_| panic!("premature impact"));
        assert_eq!(pool.flights()[0].position, [200, 0, 115]);
        let mut hits = Vec::new();
        pool.tick(&[target], &[], |e| hits.push(e));
        pool.tick(&[target], &[], |_| panic!("duplicate impact"));
        assert_eq!(hits.iter().map(|e| e.id).collect::<Vec<_>>(), [0, 1]);
        assert_eq!(
            (hits[0].contact, hits[0].point, hits[0].shot.owner),
            (Contact::Actor(ActorId(9)), [250, 0, 115], ActorId(7))
        );
    }

    #[test]
    fn sweeps_moving_targets_and_resolves_surface_then_entity_ties() {
        let mut pool = Pool::new(1).unwrap();
        let target = Target {
            id: ActorId(2),
            bounds: [(95, 105), (-60, -40), (0, 200)],
            delta: [0, 100, 0],
        };
        let other = Target {
            id: ActorId(3),
            ..target
        };
        pool.spawn(shot()).unwrap();
        pool.tick(&[other, target], &[], |e| {
            assert_eq!(e.contact, Contact::Actor(ActorId(2)))
        });
        assert!(pool.flights().is_empty());
        pool.spawn(shot()).unwrap();
        pool.tick(&[target], &[[(95, 105), (-10, 10), (0, 200)]], |e| {
            assert_eq!(e.contact, Contact::Surface)
        });
        assert!(pool.flights().is_empty());
    }

    #[test]
    fn a_group_either_spawns_every_member_or_leaves_the_pool_unchanged() {
        let mut pool = Pool::new(2).unwrap();
        let pellet = Shot {
            weapon: Weapon::Sima,
            ..shot()
        };
        let second = Shot {
            velocity: [190, 10, 0],
            ..pellet
        };
        assert_eq!(pool.spawn(pellet), Ok(0));
        assert_eq!(
            pool.spawn_group(&[pellet, second]),
            Err(SpawnError::Saturated)
        );
        assert_eq!(pool.flights().len(), 1);
        for _ in 0..5 {
            pool.tick(&[], &[], |_| {});
        }
        assert_eq!(pool.spawn_group(&[pellet, second]), Ok(1));
        assert_eq!(
            pool.flights()
                .iter()
                .map(|f| f.shot.attack)
                .collect::<Vec<_>>(),
            [19, 19]
        );
    }

    #[test]
    fn range_expires_before_obstacle_and_preserves_exact_fractional_damage() {
        let mut pool = Pool::new(1).unwrap();
        pool.spawn(Shot {
            range: 70,
            ..shot()
        })
        .unwrap();
        pool.tick(&[], &[[(80, 90), (-8, 8), (0, 200)]], |e| {
            assert_eq!((e.contact, e.point), (Contact::Expired, [70, 0, 115]));
        });
        assert!(pool.flights().is_empty());
        let mut health = Health(80_000);
        assert_eq!(health.apply(19), 19);
        assert_eq!(health.apply(25), 25);
        assert_eq!(health.0, 79_956);
    }
}
