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
    fn fits(self, map: &impl Fn(i32, i32) -> bool) -> bool {
        let extent = i32::from(self.half_width);
        if extent == 0 {
            return false;
        }
        let left = (i64::from(self.center.x) - i64::from(extent)).div_euclid(i64::from(TILE));
        let right = (i64::from(self.center.x) + i64::from(extent) - 1).div_euclid(i64::from(TILE));
        let top = (i64::from(self.center.y) - i64::from(extent)).div_euclid(i64::from(TILE));
        let bottom = (i64::from(self.center.y) + i64::from(extent) - 1).div_euclid(i64::from(TILE));
        (top..=bottom).all(|y| (left..=right).all(|x| !map(x as i32, y as i32)))
    }

    /// Sweep a bounded per-tick delta along X then Y, retaining wall sliding.
    /// Checking each crossed footprint prevents tunnelling through corners.
    pub fn advance(&mut self, dx: i16, dy: i16, blocked: impl Fn(i32, i32) -> bool) {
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
                if !candidate.fits(&blocked) {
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
}
