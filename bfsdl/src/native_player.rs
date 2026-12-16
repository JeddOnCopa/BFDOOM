//! Native player movement and vertical physics at 60 Hz.

use crate::movement::Movement;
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
    movement: Movement,
    remainder: [f64; 2],
    stamina: u32,
    sprint_run: u32,
    rest: u32,
    exhausted: bool,
    crouch_held: bool,
    slide_yaw: u8,
    #[cfg(test)]
    historical_remainder: Option<[i8; 2]>,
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
        Self::with_movement(position, yaw, profile, ceiling, Movement::default())
    }

    pub fn with_movement(
        position: Point,
        yaw: u8,
        profile: JumpProfile,
        ceiling: u16,
        movement: Movement,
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
            movement,
            remainder: [0.0; 2],
            stamina: movement.capacity * movement.refill,
            sprint_run: 0,
            rest: 0,
            exhausted: false,
            crouch_held: false,
            slide_yaw: yaw,
            #[cfg(test)]
            historical_remainder: None,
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
        #[cfg(test)]
        if self.historical_remainder.is_some() {
            return self.historical_step(input, weapon, clear);
        }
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
        let movement = self.movement;
        let crouch_pressed = input.crouch && !self.crouch_held;
        self.crouch_held = input.crouch;
        if !input.sprint && self.stamina >= movement.refill {
            self.exhausted = false;
        }
        let grounded = self.age.is_none();
        if crouch_pressed
            && grounded
            && !input.jump
            && !input.guard
            && state.slide == 0
            && self.sprint_run >= movement.minimum
        {
            state.slide = movement.slide_ticks;
            self.sprint_run = 0;
        }
        let sliding = state.slide > 0 && grounded && !input.jump && !input.guard;
        if !sliding {
            state.slide = 0;
        }
        state.sprint = !sliding
            && !self.exhausted
            && self.stamina >= movement.refill
            && grounded
            && !input.jump
            && input.sprint
            && input.forward
            && !input.back
            && !input.crouch
            && !input.guard;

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
        state.ads = input.ads && weapon != Weapon::Knife && state.recovery == 0 && !input.guard;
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
        let direction = if sliding {
            Some(self.slide_yaw)
        } else {
            offset.map(|offset| state.yaw.wrapping_add(offset))
        };
        let mut blocked = false;
        if let Some(direction) = direction {
            let angle = f64::from(direction) * std::f64::consts::TAU / 256.0;
            let (sin, cos) = angle.sin_cos();
            let displacement = if sliding {
                let elapsed = movement.slide_ticks - state.slide;
                movement.slide_distance(elapsed + 1) - movement.slide_distance(elapsed)
            } else {
                let speed = if state.sprint {
                    movement.sprint
                } else if input.crouch {
                    movement.crouch
                } else {
                    movement.walk
                };
                speed * 256.0 / 60.0 * if state.ads { 2.0 / 3.0 } else { 1.0 }
            };
            let mut body = Body {
                center: state.position,
                half_width: 32,
                height: if sliding || input.crouch { 144 } else { 256 },
            };
            for (axis, component) in [cos, sin].into_iter().enumerate() {
                let sum = component * displacement + self.remainder[axis];
                let delta = sum.round() as i16;
                self.remainder[axis] = sum - f64::from(delta);
                let previous = body.center;
                let (dx, dy) = if axis == 0 { (delta, 0) } else { (0, delta) };
                body.advance_with(dx, dy, &clear);
                if body.center.x - previous.x != i32::from(dx)
                    || body.center.y - previous.y != i32::from(dy)
                {
                    self.remainder[axis] = 0.0;
                    blocked = true;
                    if sliding {
                        break;
                    }
                }
            }
            state.position = body.center;
            if state.sprint && state.position != before {
                self.slide_yaw = direction;
            }
        }
        if sliding {
            self.rest = 0;
            if blocked {
                state.slide = 0;
            } else {
                state.slide -= 1;
                if state.slide == 0 {
                    self.stamina = (self.stamina + movement.bonus * movement.refill)
                        .min(movement.capacity * movement.refill);
                }
            }
        } else if state.sprint && state.position != before {
            self.rest = 0;
            self.sprint_run += 1;
            self.stamina -= movement.refill;
            self.exhausted = self.stamina < movement.refill;
        } else {
            state.sprint = false;
            self.sprint_run = 0;
            if grounded {
                if self.rest >= movement.delay {
                    self.stamina =
                        (self.stamina + movement.capacity).min(movement.capacity * movement.refill);
                } else {
                    self.rest += 1;
                }
            }
        }
        state.velocity = Point {
            x: state.position.x - before.x,
            y: state.position.y - before.y,
        };
        let combat = pose(*state, true);
        if input.jump && self.age.is_none() {
            self.age = Some(0);
        }
        self.vertical(input.crouch || sliding);
        combat
    }

    /// Reference used by replay tests that compare historical positions per tick.
    #[cfg(test)]
    pub fn use_historical_movement(&mut self) {
        self.historical_remainder = Some([0; 2]);
    }

    #[cfg(test)]
    fn historical_step(
        &mut self,
        input: PlayerInput,
        weapon: Weapon,
        clear: impl Fn(Body) -> bool,
    ) -> CombatPose {
        let remainder = self.historical_remainder.as_mut().unwrap();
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
            state.slide = 13;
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
            *remainder = [0; 2];
        }
        state.ads = input.ads && weapon != Weapon::Knife && state.recovery == 0 && !input.guard;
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
                36
            } else if state.slide > 0 {
                54
            } else if state.sprint {
                43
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
                        component /= 2;
                    }
                }
                let sum = component.wrapping_add(remainder[axis]);
                let delta = i16::from(sum / divisor) * 16;
                remainder[axis] = sum % divisor;
                let before_move = body;
                let (dx, dy) = if axis == 0 { (delta, 0) } else { (0, delta) };
                body.advance_with(dx, dy, &clear);
                if (axis == 0 && body.center.x - before_move.center.x != i32::from(delta))
                    || (axis == 1 && body.center.y - before_move.center.y != i32::from(delta))
                {
                    body = before_move;
                    remainder[axis] = 0;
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

    fn open_player(movement: Movement) -> Player {
        Player::with_movement(
            Point { x: 128, y: 128 },
            0,
            JumpProfile::Ms550,
            768,
            movement,
        )
        .unwrap()
    }

    fn drive(player: &mut Player, ticks: u32, input: PlayerInput) {
        for _ in 0..ticks {
            player.step(input, Weapon::Pistol, |_| true);
        }
    }

    #[test]
    fn walking_and_diagonal_distances_preserve_subunit_remainders() {
        for seconds in [1, 2, 10] {
            for right in [false, true] {
                let mut player = open_player(Movement::default());
                drive(
                    &mut player,
                    seconds * 60,
                    PlayerInput {
                        forward: true,
                        right,
                        ..PlayerInput::default()
                    },
                );
                let p = player.snapshot().position;
                assert!(
                    (f64::from(p.x - 128).hypot(f64::from(p.y - 128)) - f64::from(seconds * 128))
                        .abs()
                        <= 1.0
                );
            }
        }
    }

    #[test]
    fn tactical_slide_requires_new_press_and_recovers_once() {
        let config = Movement::default();
        let sprint = PlayerInput {
            sprint: true,
            forward: true,
            ..PlayerInput::default()
        };
        let crouch = PlayerInput {
            crouch: true,
            ..PlayerInput::default()
        };
        let mut player = open_player(config);
        drive(&mut player, 59, sprint);
        drive(&mut player, 1, crouch);
        assert_eq!(player.snapshot().slide, 0);
        let mut player = open_player(config);
        drive(&mut player, 360, sprint);
        assert_eq!(player.stamina, 0);
        let start = player.snapshot().position.x;
        drive(&mut player, u32::from(config.slide_ticks), crouch);
        assert_eq!(player.snapshot().position.x - start, 512);
        assert_eq!(player.stamina, 180 * config.refill);
        drive(&mut player, 1, crouch);
        assert_eq!(player.snapshot().slide, 0);
        drive(&mut player, 60, sprint);
        drive(&mut player, 1, crouch);
        assert!(player.snapshot().slide > 0);
    }

    #[test]
    fn interrupted_slide_does_not_refill_and_natural_recovery_is_exact() {
        let config = Movement::default();
        let mut player = open_player(config);
        drive(
            &mut player,
            360,
            PlayerInput {
                sprint: true,
                forward: true,
                ..PlayerInput::default()
            },
        );
        player.step(
            PlayerInput {
                crouch: true,
                ..PlayerInput::default()
            },
            Weapon::Pistol,
            |_| false,
        );
        assert_eq!(player.snapshot().slide, 0);
        assert_eq!(player.stamina, 0);
        drive(&mut player, config.delay, PlayerInput::default());
        assert_eq!(player.stamina, 0);
        drive(&mut player, config.refill, PlayerInput::default());
        assert_eq!(player.stamina, config.capacity * config.refill);
    }

    #[test]
    fn alternative_profile_changes_the_same_player_code() {
        let text = include_str!("../../config/movement.default.toml")
            .replace("walk_speed = 0.50", "walk_speed = 0.60");
        let mut player = open_player(Movement::parse(&text).unwrap());
        drive(
            &mut player,
            600,
            PlayerInput {
                forward: true,
                ..PlayerInput::default()
            },
        );
        assert_eq!(player.snapshot().position.x - 128, 1536);
    }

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
