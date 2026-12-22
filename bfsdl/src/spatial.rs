//! Fixed-point spatial primitives for the Kinetic profile.
//! Coordinates use 256 subunits per tile. Callers supply the obstacle map.

pub const TILE: i32 = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Body {
    pub center: Point,
    pub half_width: u8,
    pub height: u16,
}

impl Body {
    pub(crate) fn fits(self, map: &impl Fn(i32, i32) -> bool) -> bool {
        let [(left, right), (top, bottom), _] = self.volume();
        if left >= right || top >= bottom {
            return false;
        }
        let tile = |unit: i64| unit.div_euclid(i64::from(TILE)) as i32;
        (tile(top)..=tile(bottom - 1)).all(|y| (tile(left)..=tile(right - 1)).all(|x| !map(x, y)))
    }

    /// Sweep a bounded per-tick delta along X then Y, retaining wall sliding.
    /// Checking each crossed footprint prevents tunnelling through corners.
    pub fn advance(&mut self, dx: i16, dy: i16, blocked: impl Fn(i32, i32) -> bool) {
        self.advance_with(dx, dy, |candidate| candidate.fits(&blocked));
    }

    pub(crate) fn advance_with(&mut self, dx: i16, dy: i16, fits: impl Fn(Self) -> bool) {
        for (x_axis, delta) in [(true, dx), (false, dy)] {
            for _ in 0..delta.unsigned_abs().min(TILE as u16) {
                let mut candidate = *self;
                let coordinate = if x_axis {
                    &mut candidate.center.x
                } else {
                    &mut candidate.center.y
                };
                let Some(next) = coordinate.checked_add(i32::from(delta.signum())) else {
                    break;
                };
                *coordinate = next;
                if !fits(candidate) {
                    break;
                }
                *self = candidate;
            }
        }
    }

    /// The half-open volume used by collision and subsequent spatial queries.
    /// Z is relative to the floor, with the same subunits as X and Y.
    pub fn volume(self) -> [(i64, i64); 3] {
        let x = i64::from(self.center.x);
        let y = i64::from(self.center.y);
        let width = i64::from(self.half_width);
        [
            (x - width, x + width),
            (y - width, y + width),
            (0, i64::from(self.height)),
        ]
    }
}

pub(crate) fn footprint_overlaps(a: Body, b: Body) -> bool {
    a.volume()
        .into_iter()
        .zip(b.volume())
        .take(2)
        .all(|((alo, ahi), (blo, bhi))| alo < bhi && blo < ahi)
}

/// Exact segment parameter. Ratios are compared without rounding.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Fraction(i64, i64);

impl Fraction {
    pub(crate) fn point(self, start: [i32; 3], end: [i32; 3]) -> [i32; 3] {
        std::array::from_fn(|axis| {
            (i64::from(start[axis])
                + (i64::from(end[axis]) - i64::from(start[axis])) * self.0 / self.1)
                as i32
        })
    }

    pub(crate) fn within(self, range: i32, threshold: i32) -> bool {
        self.cmp(Self(i64::from(threshold), i64::from(range)))
            .is_le()
    }

    pub(crate) fn cmp(self, other: Self) -> std::cmp::Ordering {
        (i128::from(self.0) * i128::from(other.1)).cmp(&(i128::from(other.0) * i128::from(self.1)))
    }
}

/// Intersect a bounded segment with a volume, including its height.
/// A tangent with no interior overlap is rejected.
pub(crate) fn segment_entry(
    start: [i32; 3],
    end: [i32; 3],
    volume: [(i64, i64); 3],
) -> Option<Fraction> {
    let (mut enter, mut leave) = (Fraction(0, 1), Fraction(1, 1));
    for ((start, end), (low, high)) in start.into_iter().zip(end).zip(volume) {
        if low >= high {
            return None;
        }
        let start = i64::from(start);
        let delta = i64::from(end) - start;
        let (first, last) = match delta.cmp(&0) {
            std::cmp::Ordering::Equal => {
                if !(low..high).contains(&start) {
                    return None;
                }
                continue;
            }
            std::cmp::Ordering::Greater => {
                (Fraction(low - start, delta), Fraction(high - start, delta))
            }
            std::cmp::Ordering::Less => (
                Fraction(start - high, -delta),
                Fraction(start - low, -delta),
            ),
        };
        if first.cmp(enter).is_gt() {
            enter = first;
        }
        if last.cmp(leave).is_lt() {
            leave = last;
        }
        if !enter.cmp(leave).is_lt() {
            return None;
        }
    }
    Some(enter)
}

/// Return the closest visible entity ID, with deterministic ties.
/// An obstacle at the same distance as an entity wins.
pub fn query_hit(
    start: [i32; 3],
    end: [i32; 3],
    bodies: impl IntoIterator<Item = (u8, Body)>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<u8> {
    query_volumes(
        start,
        end,
        bodies.into_iter().map(|(id, body)| (id, body.volume())),
        obstacles,
    )
}

pub(crate) fn query_volumes(
    start: [i32; 3],
    end: [i32; 3],
    targets: impl IntoIterator<Item = (u8, [(i64, i64); 3])>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<u8> {
    query_volume_entry(start, end, targets, obstacles).map(|(id, _)| id)
}

pub(crate) fn query_volume_entry(
    start: [i32; 3],
    end: [i32; 3],
    targets: impl IntoIterator<Item = (u8, [(i64, i64); 3])>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<(u8, Fraction)> {
    let wall = obstacles
        .into_iter()
        .filter_map(|volume| segment_entry(start, end, volume))
        .min_by(|a, b| a.cmp(*b));
    targets
        .into_iter()
        .filter_map(|(id, volume)| segment_entry(start, end, volume).map(|distance| (id, distance)))
        .filter(|(_, distance)| wall.is_none_or(|wall| distance.cmp(wall).is_lt()))
        .min_by(|(a_id, a), (b_id, b)| a.cmp(*b).then_with(|| a_id.cmp(b_id)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(x: i32, y: i32) -> Body {
        Body {
            center: Point { x, y },
            half_width: 48,
            height: 200,
        }
    }

    #[test]
    fn same_volume_controls_collision_and_wall_slide() {
        let mut actor = body(400, 370);
        actor.advance(200, 90, |x, _| x == 2);
        assert_eq!(actor.center, Point { x: 464, y: 460 });
        assert_eq!(actor.volume()[0], (416, 512));
    }

    #[test]
    fn crossing_a_tile_boundary_keeps_every_subunit() {
        let mut actor = body(500, 350);
        for x in 501..530 {
            actor.advance(1, 0, |_, _| false);
            assert_eq!(actor.center.x, x);
        }
    }

    #[test]
    fn negative_coordinates_use_euclidean_tiles() {
        let mut actor = body(48, 350);
        actor.advance(-40, 0, |x, _| x < 0);
        assert_eq!(actor.center.x, 48);
    }
    #[test]
    fn hit_queries_share_body_bounds_and_reject_above_and_beside() {
        let target = body(380, 256);
        assert_eq!(
            query_hit([0, 256, 199], [500, 256, 199], [(1, target)], []),
            Some(1)
        );
        assert_eq!(
            query_hit([0, 256, 200], [500, 256, 200], [(1, target)], []),
            None
        );
        assert_eq!(
            query_hit([0, 304, 90], [500, 304, 90], [(1, target)], []),
            None
        );
    }

    #[test]
    fn wall_occludes_and_entity_ties_follow_stable_ids() {
        let target = body(380, 256);
        let wall = [(332, 360), (0, 512), (0, 256)];
        let start = [0, 256, 100];
        let end = [500, 256, 100];
        assert_eq!(
            query_hit(start, end, [(4, target), (2, target)], []),
            Some(2)
        );
        assert_eq!(query_hit(start, end, [(2, target)], [wall]), None);
        assert_eq!(query_hit(end, start, [(2, target)], [wall]), Some(2));
    }
}
