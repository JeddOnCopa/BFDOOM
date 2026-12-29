//! BFN v3 player rules expressed in typed state. Horizontal intent retains
//! the historical signed-byte remainder and sixteenth-cell grid.

use crate::movement_config::MovementConfig;
use crate::native_core::{Aim, Weapon};
use crate::spatial::{Body, Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpProfile {
    Ms450,
    Ms550,
    Ms650,
}

impl JumpProfile {
    fn ticks(self) -> u16 {
        match self {
            Self::Ms450 => 27,
            Self::Ms550 => 33,
            Self::Ms650 => 39,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerInput {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub yaw_delta: i8,
    pub pitch_delta: i8,
    pub sprint: bool,
    pub crouch: bool,
    pub ads: bool,
    pub guard: bool,
    pub jump: bool,
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerSnapshot {
    pub position: Point,
    pub velocity: Point,
    pub yaw: u8,
    pub pitch: u8,
    pub height: u16,
    pub vertical_velocity: i16,
    pub eye: u16,
    pub body_height: u16,
    pub sprint: bool,
    pub slide: u8,
    pub recovery: u8,
    pub ads: bool,
    pub guard: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CombatPose {
    pub aim: Aim,
    pub fire_allowed: bool,
}

pub struct Player {
    state: PlayerSnapshot,
    remainder: [i8; 2],
    custom_walk_remainder: [i32; 2],
    movement: MovementConfig,
    age: Option<u16>,
    profile: JumpProfile,
    ceiling: u16,
}

impl Player {
    pub fn new(
        position: Point,
        yaw: u8,
        profile: JumpProfile,
        ceiling: u16,
    ) -> Result<Self, &'static str> {
        Self::with_movement(position, yaw, profile, ceiling, MovementConfig::default())
    }

    pub fn with_movement(
        position: Point,
        yaw: u8,
        profile: JumpProfile,
        ceiling: u16,
        movement: MovementConfig,
    ) -> Result<Self, &'static str> {
        if !(256..=768).contains(&ceiling) || position.x % 16 != 0 || position.y % 16 != 0 {
            return Err("invalid BFN v3 player position or ceiling");
        }
        Ok(Self {
            state: PlayerSnapshot {
                position,
                yaw,
                pitch: 8,
                height: 0,
                vertical_velocity: 0,
                eye: 192,
                body_height: 256,
                velocity: Point { x: 0, y: 0 },
                sprint: false,
                slide: 0,
                recovery: 0,
                ads: false,
                guard: false,
            },
            remainder: [0; 2],
            custom_walk_remainder: [0; 2],
            movement,
            age: None,
            profile,
            ceiling,
        })
    }

    pub fn snapshot(&self) -> PlayerSnapshot {
        self.state
    }

    pub fn step(
        &mut self,
        input: PlayerInput,
        weapon: Weapon,
        clear: impl Fn(Body) -> bool,
    ) -> CombatPose {
        self.step_with_walk_ratio(input, weapon, None, clear)
    }

    pub(crate) fn step_with_walk_ratio(
        &mut self,
        input: PlayerInput,
        weapon: Weapon,
        ratio: Option<(u16, u16)>,
        clear: impl Fn(Body) -> bool,
    ) -> CombatPose {
        let pose = |state: PlayerSnapshot, enabled| CombatPose {
            aim: Aim {
                eye: [state.position.x, state.position.y, i32::from(state.eye)],
                yaw: state.yaw,
                pitch: state.pitch,
            },
            fire_allowed: enabled && state.recovery == 0 && !state.guard,
        };
        if input.paused {
            return pose(self.state, false);
        }
        let state = &mut self.state;
        state.yaw = state
            .yaw
            .wrapping_add_signed(input.yaw_delta)
            .wrapping_add_signed(i8::from(input.turn_right) - i8::from(input.turn_left));
        state.pitch = state.pitch.saturating_add_signed(input.pitch_delta).min(16);
        state.guard = input.guard;
        let was_sprint = state.sprint;
        state.sprint = input.sprint
            && input.forward
            && !input.back
            && !input.crouch
            && self.age.is_none()
            && !input.guard;
        state.slide = state.slide.saturating_sub(1);
        if was_sprint && input.crouch && self.age.is_none() {
            state.slide = self.movement.slide_ticks;
        }
        if self.age.is_some() {
            state.slide = 0;
        }
        let recovery = match weapon {
            Weapon::Pistol | Weapon::Knife => 9,
            Weapon::Shotgun => 17,
            Weapon::Rifle => 13,
        };
        if state.slide > 0 {
            state.sprint = false;
            state.recovery = recovery + 2;
        }
        state.recovery = if state.sprint {
            recovery + 1
        } else {
            state.recovery.saturating_sub(1)
        };
        if state.sprint != was_sprint {
            self.remainder = [0; 2];
        }
        state.ads = input.ads && weapon != Weapon::Knife && state.recovery == 0 && !input.guard;
        let walk_percent = ratio.map_or(self.movement.walk_speed_percent, |(agile, baseline)| {
            self.movement.walk_speed_percent * i32::from(agile) / i32::from(baseline.max(1))
        });
        let custom_walk =
            walk_percent != 100 && state.slide == 0 && !state.sprint && !state.ads && !input.crouch;
        if !custom_walk {
            self.custom_walk_remainder = [0; 2];
        }
        let before = state.position;
        let forward = i8::from(input.forward) - i8::from(input.back);
        let side = i8::from(input.right) - i8::from(input.left);
        let offset = match (forward, side) {
            (1, 0) => Some(0),
            (1, 1) => Some(32),
            (0, 1) => Some(64),
            (-1, 1) => Some(96),
            (-1, 0) => Some(128),
            (-1, -1) => Some(160),
            (0, -1) => Some(192),
            (1, -1) => Some(224),
            _ => None,
        };
        if let Some(offset) = offset {
            let angle = f64::from(state.yaw.wrapping_add(offset)) * std::f64::consts::TAU / 256.0;
            let (sin, cos) = angle.sin_cos();
            let divisor = if state.slide > 7 {
                self.movement.slide_fast_divisor
            } else if state.slide > 0 {
                self.movement.slide_slow_divisor
            } else if state.sprint {
                self.movement.sprint_divisor
            } else {
                64
            };
            let mut body = Body {
                center: state.position,
                half_width: 32,
                height: 256,
            };
            for (axis, component) in [cos, sin].into_iter().enumerate() {
                let mut component = (64.0 * component).round() as i8;
                if state.slide == 0 {
                    if state.ads {
                        component -= component / 3;
                    }
                    if input.crouch {
                        component /= self.movement.crouch_divisor;
                    }
                }
                let delta = if custom_walk {
                    // Only an explicitly tuned standing walk uses hundredths of intent.
                    // The default profile follows the original signed-byte calculation.
                    self.remainder[axis] = 0;
                    let sum =
                        i32::from(component) * walk_percent + self.custom_walk_remainder[axis];
                    let divisor = i32::from(divisor) * 100;
                    self.custom_walk_remainder[axis] = sum % divisor;
                    (sum / divisor) as i16 * 16
                } else {
                    let sum = component.wrapping_add(self.remainder[axis]);
                    self.remainder[axis] = sum % divisor;
                    i16::from(sum / divisor) * 16
                };
                let before_move = body;
                let (dx, dy) = if axis == 0 { (delta, 0) } else { (0, delta) };
                body.advance_with(dx, dy, &clear);
                if (axis == 0 && body.center.x - before_move.center.x != i32::from(delta))
                    || (axis == 1 && body.center.y - before_move.center.y != i32::from(delta))
                {
                    body = before_move;
                    self.remainder[axis] = 0;
                    self.custom_walk_remainder[axis] = 0;
                }
            }
            state.position = body.center;
        }
        state.velocity = Point {
            x: state.position.x - before.x,
            y: state.position.y - before.y,
        };
        let combat = pose(*state, true);
        if input.jump && self.age.is_none() {
            self.age = Some(0);
        }
        self.vertical(input.crouch);
        combat
    }

    pub(crate) fn configure_ceiling(&mut self, units: u16) {
        self.ceiling = units;
    }

    fn vertical(&mut self, crouch: bool) {
        let state = &mut self.state;
        let previous = state.height;
        let standing_limit = (self.ceiling - 256).min(160);
        if let Some(age) = self.age {
            let age = age + 1;
            let duration = self.profile.ticks();
            if age == duration {
                state.height = 0;
                self.age = None;
            } else {
                let n = u32::from(duration);
                let a = u32::from(age);
                let altitude = if age == duration / 2 || age == duration.div_ceil(2) {
                    160
                } else {
                    ((640 * a * (n - a) + n * n / 2) / (n * n)) as u16
                };
                let limit = if crouch || previous > standing_limit {
                    (self.ceiling - 144).min(160)
                } else {
                    standing_limit
                };
                state.height = altitude.min(limit);
                self.age = Some(if altitude > limit && age < duration / 2 {
                    duration - age
                } else {
                    age
                });
            }
        }
        state.vertical_velocity = if self.age.is_some() {
            state.height as i16 - previous as i16
        } else {
            0
        };
        let low = crouch || state.height > standing_limit;
        state.body_height = if low { 144 } else { 256 };
        state.eye = state.height + if low { 112 } else { 192 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_jump_profile_reaches_the_same_apex_and_lands_at_its_own_tick() {
        for (profile, duration) in [
            (JumpProfile::Ms450, 27),
            (JumpProfile::Ms550, 33),
            (JumpProfile::Ms650, 39),
        ] {
            let mut player = Player::new(Point { x: 128, y: 128 }, 0, profile, 768).unwrap();
            let mut peak = 0;
            for tick in 1..=duration {
                player.step(
                    PlayerInput {
                        jump: tick == 1 || tick == 5,
                        ..PlayerInput::default()
                    },
                    Weapon::Pistol,
                    |_| true,
                );
                let state = player.snapshot();
                peak = peak.max(state.height);
                assert_eq!(state.height == 0, tick == duration);
                assert_eq!(state.eye, 192 + state.height);
            }
            assert_eq!(peak, 160);
            assert_eq!(player.snapshot().vertical_velocity, 0);
        }
    }

    #[test]
    fn low_ceiling_and_crouch_share_the_authoritative_eye_and_body() {
        let mut player = Player::new(Point { x: 128, y: 128 }, 0, JumpProfile::Ms550, 320).unwrap();
        for tick in 0..34 {
            player.step(
                PlayerInput {
                    jump: tick == 0,
                    ..PlayerInput::default()
                },
                Weapon::Pistol,
                |_| true,
            );
            let state = player.snapshot();
            assert!(state.height + state.body_height <= 320);
        }
        player.step(
            PlayerInput {
                jump: true,
                crouch: true,
                ..PlayerInput::default()
            },
            Weapon::Pistol,
            |_| true,
        );
        for _ in 0..34 {
            player.step(PlayerInput::default(), Weapon::Pistol, |_| true);
            let state = player.snapshot();
            assert!(state.height + state.body_height <= 320);
        }
    }
}
