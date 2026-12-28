use crate::bridge::{MAX_ACTORS, World};

const DAMAGE_TICKS: u16 = 18;
const HIT_TICKS: u16 = 7;
const CRITICAL_HP: u8 = 1;

#[derive(Clone, Copy)]
enum Query {
    Contact(u8),
    Shot(usize),
}

#[derive(Default)]
pub struct Feedback {
    level: Option<u8>,
    health: u8,
    hp: [u8; MAX_ACTORS],
    pending: Option<Query>,
    damage: Option<(u16, u8)>,
    hit: Option<u16>,
    tick: u16,
    damage_duration: Option<u16>,
}

impl Feedback {
    /// At the next BFVM input boundary, verify the result on the authoritative tape.
    pub fn observe(&mut self, world: &World<'_>) -> Option<usize> {
        self.sample(
            world.hud[7],
            world.tick,
            world.hud[0],
            world.actors.map(|a| a.hp),
        )
    }

    fn sample(&mut self, level: u8, tick: u16, health: u8, hp: [u8; MAX_ACTORS]) -> Option<usize> {
        let mut confirmed = None;
        if self.level.replace(level) != Some(level) {
            self.damage = None;
            self.hit = None;
            self.pending = None;
        } else {
            let pending = self.pending.take();
            if health < self.health {
                let direction = match pending {
                    Some(Query::Contact(side)) => side,
                    _ => 0,
                };
                self.damage = Some((tick, direction));
            }
            if let Some(Query::Shot(index)) = pending {
                if hp[index] < self.hp[index] {
                    self.hit = Some(tick);
                    confirmed = Some(index);
                }
            }
        }
        self.health = health;
        self.hp = hp;
        self.tick = tick;
        if self
            .damage
            .is_some_and(|(start, _)| tick.wrapping_sub(start) >= DAMAGE_TICKS)
        {
            self.damage = None;
        }
        if self
            .hit
            .is_some_and(|start| tick.wrapping_sub(start) >= HIT_TICKS)
        {
            self.hit = None;
        }
        confirmed
    }

    pub fn query(&mut self, request: &[u8], reply: u8) {
        self.pending = match request {
            [b'B', b'F', b'S', 1, 5, _] if (1..=4).contains(&reply) => Some(Query::Contact(reply)),
            [b'B', b'F', b'S', 1, 3 | 7] | [b'B', b'F', b'S', 1, 8, _, _] => (reply & 15)
                .checked_sub(1)
                .map(usize::from)
                .filter(|&slot| slot < MAX_ACTORS)
                .map(Query::Shot),
            _ => None,
        };
    }

    pub(crate) fn set_damage_duration(&mut self, ticks: u16) {
        self.damage_duration = Some(ticks);
    }

    pub(crate) fn native_frame(&mut self, tick: u16, health: u8, hit: bool, damage: Option<u8>) {
        self.tick = tick;
        self.health = health;
        if hit {
            self.hit = Some(tick);
        }
        if let Some(direction) = damage {
            self.damage = Some((tick, direction));
        }
        self.hit = self
            .hit
            .filter(|start| tick.wrapping_sub(*start) < HIT_TICKS);
        self.damage = self.damage.filter(|(start, _)| {
            tick.wrapping_sub(*start) < self.damage_duration.unwrap_or(DAMAGE_TICKS)
        });
    }

    pub fn visible_events(&self) -> [bool; 3] {
        [
            self.damage.is_some(),
            self.damage.is_some_and(|(_, side)| side != 0),
            self.hit.is_some(),
        ]
    }

    pub fn gpu_pulses(&self) -> (f32, f32, u8, bool) {
        let hit = self.hit.map_or(0., |start| {
            f32::from(HIT_TICKS.saturating_sub(self.tick.wrapping_sub(start)))
                / f32::from(HIT_TICKS)
        });
        let (damage, side) = self.damage.map_or((0., 0), |(start, side)| {
            (
                f32::from(
                    self.damage_duration
                        .unwrap_or(DAMAGE_TICKS)
                        .saturating_sub(self.tick.wrapping_sub(start)),
                ) / f32::from(self.damage_duration.unwrap_or(DAMAGE_TICKS)),
                side,
            )
        });
        (hit, damage, side, self.health == CRITICAL_HP)
    }

    pub fn draw(&self, rgb: &mut [u8], (w, h): (usize, usize), reduced: bool, mono: bool) {
        let view = h - 12;
        let ink = if mono { [220, 220, 220] } else { [235, 42, 48] };
        let mut pixel = |x, y, color: [u8; 3], alpha: u16| {
            let i = (y * w + x) * 3;
            for (dst, src) in rgb[i..i + 3].iter_mut().zip(color) {
                *dst = ((u16::from(*dst) * (256 - alpha) + u16::from(src) * alpha) / 256) as u8;
            }
        };
        if self.health == CRITICAL_HP {
            for y in view..view + 2 {
                for x in 0..w {
                    pixel(x, y, ink, 225);
                }
            }
        }
        if let Some((start, direction)) = self.damage {
            let life = DAMAGE_TICKS.saturating_sub(self.tick.wrapping_sub(start));
            let alpha = life * if reduced { 3 } else { 9 };
            let band = if reduced { 2 } else { (view / 36).max(3) };
            for y in 0..view {
                let width = if y < band || y >= view - band {
                    w
                } else {
                    band
                };
                for x in 0..width {
                    pixel(x, y, ink, alpha);
                    if width != w {
                        pixel(w - 1 - x, y, ink, alpha);
                    }
                }
            }
            let (x, y) = match direction {
                1 => (w / 2, band + 5),
                2 => (w - band - 6, view / 2),
                3 => (w / 2, view - band - 6),
                4 => (band + 5, view / 2),
                _ => (0, 0),
            };
            if direction != 0 {
                for delta in 0..11 {
                    for line in 0..3 {
                        if direction % 2 != 0 {
                            pixel(x + delta - 5, y + line, ink, life * 13);
                        } else {
                            pixel(x + line, y + delta - 5, ink, life * 13);
                        }
                    }
                }
            }
        }
        if let Some(start) = self.hit {
            let alpha = HIT_TICKS.saturating_sub(self.tick.wrapping_sub(start)) * 31;
            for offset in 4..9 {
                for (x, y) in [
                    (w / 2 - offset, view / 2 - offset),
                    (w / 2 + offset, view / 2 - offset),
                    (w / 2 - offset, view / 2 + offset),
                    (w / 2 + offset, view / 2 + offset),
                ] {
                    pixel(x, y, [240, 240, 240], alpha);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_need_authoritative_deltas_and_keep_the_confirmed_side() {
        let mut f = Feedback::default();
        f.sample(1, 9, 5, [4, 0, 0, 0]);
        f.query(b"BFS\x01\x05\x01", 4);
        f.sample(1, 9, 5, [4, 0, 0, 0]);
        assert!(f.damage.is_none());
        f.query(b"BFS\x01\x05\x01", 2);
        f.sample(1, 10, 4, [4, 0, 0, 0]);
        assert_eq!(f.damage, Some((10, 2)));
        f.query(b"BFS\x01\x07", 0);
        f.sample(1, 10, 4, [4, 0, 0, 0]);
        assert!(f.hit.is_none());
        f.query(b"BFS\x01\x07", 0x21);
        f.sample(1, 11, 4, [1, 0, 0, 0]);
        assert_eq!(f.hit, Some(11));
        f.sample(1, 28, 4, [1, 0, 0, 0]);
        assert!(f.hit.is_none() && f.damage.is_none());
    }

    #[test]
    fn critical_and_reduced_damage_can_be_seen_without_tinting_the_center() {
        let mut f = Feedback::default();
        f.sample(1, 1, 2, [0; MAX_ACTORS]);
        f.sample(1, 2, 1, [0; MAX_ACTORS]);
        assert_eq!(f.damage, Some((2, 0)));
        let mut normal = vec![0; 320 * 200 * 3];
        let mut reduced = normal.clone();
        f.draw(&mut normal, (320, 200), false, false);
        f.draw(&mut reduced, (320, 200), true, false);
        assert!(normal[0] > reduced[0] && reduced[0] > 0);
        assert!(reduced[320 * 188 * 3] > 0);
        assert_eq!(normal[(320 * 100 + 160) * 3], 0);
    }
}
