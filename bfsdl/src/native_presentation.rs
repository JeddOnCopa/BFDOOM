use crate::bridge::{Actor, Terrain, World, MAX_ACTORS};
use crate::combat_feedback::Feedback;
use crate::native::{self, RenderPose, WeaponPose};
use crate::native_core::{Event, Weapon};
use crate::native_map::Family;
use crate::native_world::{Lab, Outcome, TickInput, WorldEvent};
use std::time::Instant;

#[derive(Default)]
struct Effects {
    flash: u8,
    swing: u8,
    bob: u8,
    hint: u8,
    hint_ticks: u8,
    actors: [(u8, u8); MAX_ACTORS],
    recoil: u8,
    guard_impact: u8,
    arsenal_contact: u8,
    arsenal_shot: u8,
    arsenal_weapon: Option<Weapon>,
}

pub struct Presentation {
    identity_threshold: Option<(u8, u8)>,
    renderer: native::Renderer,
    feedback: Feedback,
    effects: Effects,
    events: Vec<WorldEvent>,
    explored: [bool; 48 * 48],
    camera: native::PlanarCamera,
    stance: native::StanceCamera,
    ads: f64,
    sprint: f64,
}

impl Default for Presentation {
    fn default() -> Self {
        let mut renderer = native::Renderer::default();
        renderer.enable_hostility_preview(true);
        renderer.combat_intelligence_preview = true;
        Self {
            identity_threshold: None,
            renderer,
            feedback: Feedback::default(),
            effects: Effects::default(),
            events: Vec::new(),
            explored: [false; 48 * 48],
            camera: native::PlanarCamera::default(),
            stance: native::StanceCamera::default(),
            ads: 0.0,
            sprint: 0.0,
        }
    }
}

fn damage_side(dx: f64, dy: f64, fx: f64, fy: f64) -> u8 {
    let (forward, side) = (dx * fx + dy * fy, dy * fx - dx * fy);
    if forward.abs() >= side.abs() {
        if forward >= 0.0 {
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

impl Presentation {
    pub fn environment_camera(
        &mut self,
        lab: &Lab,
        now: Instant,
        fov: f64,
        pending_look: (i8, i8),
        fraction: (f64, f64),
    ) -> ((f64, f64), f64, (f64, f64), f64, f64) {
        let state = lab.snapshot();
        let mut world = world_view(&state, &self.effects, &self.explored, false);
        world.yaw = world.yaw.wrapping_add_signed(pending_look.0);
        world.pitch = world.pitch.saturating_add_signed(pending_look.1).min(16);
        let (direction, pitch) = native::precise_look(world.yaw, world.pitch, fraction);
        (
            self.camera.origin(&world, now),
            self.stance.eye(&world, now) / 16.,
            direction,
            pitch,
            (fov - self.ads * 12.).max(60.),
        )
    }

    pub fn gpu_pistol_pose(
        &self,
        lab: &Lab,
        sway: (f64, f64),
        vibration: f64,
        effects: bool,
        ascension: bool,
    ) -> Option<crate::viewmodel::volume::Pose> {
        use crate::viewmodel::volume::Weapon;
        let state = lab.snapshot();
        let world = world_view(&state, &self.effects, &self.explored, false);
        let weapon = Weapon::from_slot(world.hud[1])?;
        if !ascension && weapon != Weapon::Pistol {
            return None;
        }
        let shot = if effects && weapon != Weapon::Knife {
            f64::from(world.flash) / if weapon == Weapon::Rifle { 4.0 } else { 8.0 }
        } else {
            0.0
        };
        let bob = if effects {
            (f64::from(world.bob) * 0.24).sin()
        } else {
            0.0
        };
        let sway = if effects {
            (sway.0, sway.1 + f64::from(world.guard_impact) * 0.18)
        } else {
            (0., 0.)
        };
        let ring = native::weapon_vibration(world.tick, shot, vibration);
        Some(native::volume_pose(
            &world,
            weapon,
            self.sprint,
            state.player.slide != 0,
            sway,
            self.ads,
            shot,
            bob,
            ring,
        ))
    }

    pub fn enable_anatomical_preview(&mut self, enabled: bool) {
        self.renderer.enable_anatomical_preview(enabled);
    }

    pub fn anatomy_times(&self) -> [std::time::Duration; 2] {
        self.renderer.anatomy_times()
    }

    pub fn set_graphics_profile(&mut self, profile: crate::graphics_profile::GraphicsProfile) {
        self.renderer.set_graphics_profile(profile);
    }

    pub fn step(&mut self, lab: &mut Lab, input: TickInput, now: Instant) {
        self.step_with_look(lab, input, now, (0.0, 0.0));
    }

    pub fn step_with_look(
        &mut self,
        lab: &mut Lab,
        input: TickInput,
        now: Instant,
        fraction: (f64, f64),
    ) {
        self.events.clear();
        let previous = lab.combat().snapshot().tick;
        lab.step_with_look(input, fraction, |event| self.events.push(event));
        let state = lab.snapshot();
        if state.combat.tick == previous {
            return;
        }

        let effect = &mut self.effects;
        effect.flash = effect.flash.saturating_sub(1);
        effect.arsenal_shot = effect.arsenal_shot.saturating_sub(1);
        effect.arsenal_contact = effect.arsenal_contact.saturating_sub(1);
        effect.swing = effect.swing.saturating_sub(1);
        effect.guard_impact = effect.guard_impact.saturating_sub(1);
        effect.hint_ticks = effect.hint_ticks.saturating_sub(1);
        effect.recoil = effect
            .recoil
            .saturating_sub(u8::from(state.combat.tick % 2 == 1));
        for (_, timer) in &mut effect.actors {
            *timer = timer.saturating_sub(1);
        }
        if state.player.velocity.x != 0 || state.player.velocity.y != 0 {
            effect.bob = (effect.bob + 1) % 16;
        }

        let mut hit = false;
        let mut damage = None;
        for event in self.events.iter().copied() {
            let hint = match event {
                WorldEvent::Combat(Event::Attack {
                    weapon: Weapon::Knife,
                }) => {
                    effect.swing = 12;
                    None
                }
                WorldEvent::Combat(Event::Attack { weapon }) => {
                    effect.arsenal_shot = 8;
                    effect.arsenal_weapon = Some(weapon);
                    effect.flash = if weapon == Weapon::Rifle { 4 } else { 7 };
                    if weapon == Weapon::Rifle {
                        effect.recoil = effect.recoil.saturating_add(5).min(16);
                    }
                    None
                }
                WorldEvent::Combat(Event::Damage { target, .. })
                | WorldEvent::BallisticDamage { target, .. } => {
                    hit = true;
                    effect.actors[target.0] = (3, 10);
                    None
                }
                WorldEvent::Combat(Event::Killed { target }) => {
                    effect.actors[target.0] = (4, 24);
                    None
                }
                WorldEvent::BallisticPlayerDamaged { incoming, .. } => {
                    let (fx, fy) = native::aim_vector(state.player.yaw);
                    damage = Some(damage_side(
                        -f64::from(incoming[0]),
                        -f64::from(incoming[1]),
                        fx,
                        fy,
                    ));
                    None
                }
                WorldEvent::PlayerDamaged { attacker, .. } => {
                    damage = Some(state.actors[attacker.0].map_or(0, |actor| {
                        let dx = f64::from(actor.body.center.x - state.player.position.x);
                        let dy = f64::from(actor.body.center.y - state.player.position.y);
                        let (fx, fy) = native::aim_vector(state.player.yaw);
                        damage_side(dx, dy, fx, fy)
                    }));
                    None
                }
                WorldEvent::GuardImpact { .. } => {
                    effect.guard_impact = 8;
                    None
                }
                WorldEvent::DoorOpened { .. } | WorldEvent::Collected(_) => {
                    effect.arsenal_contact = 12;
                    None
                }
                WorldEvent::DoorLocked => Some(1),
                WorldEvent::Combat(Event::DryFire) => Some(3),
                WorldEvent::Combat(Event::ReloadStarted) => Some(5),
                _ => None,
            };
            if let Some(hint) = hint {
                effect.hint = hint;
                effect.hint_ticks = 120;
            }
        }
        let feedback_hp = if lab.health_phase().is_some() && state.combat.health != 0 {
            let (percent, maximum) = self.identity_threshold.unwrap_or((20, 100));
            if u16::from(state.combat.health) * 100 <= u16::from(percent) * u16::from(maximum) {
                1
            } else {
                2
            }
        } else {
            state.combat.health
        };
        self.feedback
            .native_frame(state.combat.tick as u16, feedback_hp, hit, damage);
        let ads = f64::from(u8::from(state.player.ads));
        let sprint = f64::from(u8::from(state.player.sprint || state.player.slide != 0));
        let ads_step = lab
            .ballistic_ads_ticks()
            .map_or(0.16, |ticks| 1.0 / f64::from(ticks.max(1)));
        self.ads += (ads - self.ads).clamp(-ads_step, ads_step);
        self.sprint += (sprint - self.sprint).clamp(-0.24, 0.24);

        let world = world_view(&state, &self.effects, &self.explored, false);
        self.camera.observe(&world, now);
        self.stance.eye(&world, now);
    }

    pub fn arsenal_shot_light(&self) -> f32 {
        let level = f32::from(self.effects.arsenal_shot) / 8.;
        level * level
    }

    pub fn arsenal_flash(&self, weapon: Weapon, reduced: bool) -> f32 {
        if self.effects.arsenal_weapon != Some(weapon) {
            return 0.;
        }
        let light = self.arsenal_shot_light();
        if reduced {
            light * 0.35
        } else {
            light
        }
    }

    pub fn reticle_opacity(&self) -> f64 {
        if self.ads >= 0.9 {
            0.
        } else {
            native::sprint_opacity(self.sprint)
        }
    }

    pub fn arsenal_contact_light(&self) -> f32 {
        f32::from(self.effects.arsenal_contact) / 12.
    }

    pub fn ads(&self) -> f64 {
        self.ads
    }
    pub fn configure_identity_feedback(&mut self, ticks: u16, critical: u8, maximum: u8) {
        self.identity_threshold = Some((critical, maximum));
        self.feedback.set_damage_duration(ticks);
    }

    pub fn feedback(&self) -> &crate::combat_feedback::Feedback {
        &self.feedback
    }

    pub fn events(&self) -> &[WorldEvent] {
        &self.events
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        lab: &Lab,
        size: (usize, usize),
        rays: usize,
        fov: f64,
        options: crate::hybrid::Options,
        pixels: &mut Vec<u8>,
        font: impl Fn(char) -> Option<[u8; 8]>,
        now: Instant,
        paused: bool,
        hitboxes: bool,
        sway: (f64, f64),
        vibration: f64,
        layered: bool,
        pending_look: (i8, i8),
    ) -> Result<(), &'static str> {
        self.draw_with_look(
            lab,
            size,
            rays,
            fov,
            options,
            pixels,
            font,
            now,
            paused,
            hitboxes,
            sway,
            vibration,
            layered,
            pending_look,
            (0.0, 0.0),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_with_look(
        &mut self,
        lab: &Lab,
        size: (usize, usize),
        rays: usize,
        fov: f64,
        options: crate::hybrid::Options,
        pixels: &mut Vec<u8>,
        font: impl Fn(char) -> Option<[u8; 8]>,
        now: Instant,
        paused: bool,
        hitboxes: bool,
        sway: (f64, f64),
        vibration: f64,
        layered: bool,
        pending_look: (i8, i8),
        fraction: (f64, f64),
    ) -> Result<(), &'static str> {
        let state = lab.snapshot();
        let yaw = state.player.yaw.wrapping_add_signed(pending_look.0);
        let adjusted_fov = (fov - self.ads * 12.0).max(60.0);
        discover(
            state.terrain,
            state.player.position,
            yaw,
            adjusted_fov,
            &mut self.explored,
        );
        let mut world = world_view(&state, &self.effects, &self.explored, paused);
        world.yaw = world.yaw.wrapping_add_signed(pending_look.0);
        world.pitch = world.pitch.saturating_add_signed(pending_look.1).min(16);
        let enemies = state.actors.map(|actor| {
            actor.map_or((0.0, 0.0), |actor| {
                (
                    f64::from(actor.body.center.x) / 256.0,
                    f64::from(actor.body.center.y) / 256.0,
                )
            })
        });
        let eye = self.stance.eye(&world, now);
        let origin = self.camera.origin(&world, now);
        self.renderer.draw_with_look(
            &world,
            native::Lens::new(size, rays, adjusted_fov)?,
            options,
            pixels,
            font,
            RenderPose {
                origin,
                eye_subunits: eye,
                enemies,
                hitboxes,
                kinetic_weapon: Some(WeaponPose {
                    sprint: self.sprint,
                    sliding: state.player.slide != 0,
                    sway: if options.effects {
                        (sway.0, sway.1 + f64::from(world.guard_impact) * 0.18)
                    } else {
                        sway
                    },
                    vibration,
                    ads: self.ads,
                    rifle_recoil: f64::from(self.effects.recoil) / 16.0,
                    layered_viewmodel: layered,
                    spread: Some(state.spread),
                }),
            },
            fraction,
        );
        self.feedback
            .draw(pixels, size, !options.effects, options.monochrome);
        Ok(())
    }
}

fn discover(
    map: &crate::native_map::Map,
    position: crate::spatial::Point,
    yaw: u8,
    fov: f64,
    explored: &mut [bool],
) {
    let (width, height) = map.dimensions();
    let origin = (f64::from(position.x) / 256.0, f64::from(position.y) / 256.0);
    let (fx, fy) = native::aim_vector(yaw);
    let tangent = (fov.to_radians() * 0.5).tan();
    // Discovery is a presentation operation and stops at the first surface.
    for column in -16..=16 {
        let plane = f64::from(column) * tangent / 16.0;
        let mut first = false;
        native::cast_tiles(
            (width, height),
            |x, y| {
                let material = map.tile(x, y).material();
                if !first
                    && b"ACGHK".contains(&material)
                    && (0..width as i32).contains(&x)
                    && (0..height as i32).contains(&y)
                {
                    explored[y as usize * width + x as usize] = true;
                    first = true;
                }
                material
            },
            origin,
            (fx - fy * plane, fy + fx * plane),
        );
    }
}

fn world_view<'a>(
    state: &crate::native_world::LabSnapshot<'a>,
    effects: &Effects,
    explored: &'a [bool],
    paused: bool,
) -> World<'a> {
    let player = state.player;
    let height = ((player.height + 8) / 16) as u8;
    let eye = ((player.eye - player.height) / 16) as u8 + height;
    let actors = std::array::from_fn(|index| {
        state.actors[index].map_or(Actor::default(), |actor| {
            let (phase, timer) = effects.actors[index];
            let (phase, timer) = if actor.health != 0 && actor.attack_ticks != 0 {
                (2, actor.attack_ticks)
            } else {
                (phase, timer)
            };
            Actor {
                x: (actor.body.center.x / 256) as u8,
                y: (actor.body.center.y / 256) as u8,
                hp: actor.health,
                kind: match actor.family {
                    Family::Sentry => b'E',
                    Family::Stalker => b'S',
                    Family::Tank => b'T',
                    Family::Boss => b'Z',
                },
                phase,
                timer,
            }
        })
    });
    World {
        terrain: Terrain::Native(state.terrain, explored),
        x: (player.position.x / 16) as u16,
        y: (player.position.y / 16) as u16,
        yaw: player.yaw,
        eye,
        pitch: player.pitch,
        height,
        vertical_position: player.height,
        vertical_velocity: player.vertical_velocity,
        precise_vertical: true,
        tick: state.combat.tick as u16,
        hud: [
            state.combat.health,
            state.weapon.weapon.slot() as u8,
            u8::from(state.key),
            u8::from(player.guard),
            u8::from(paused || state.outcome != Outcome::Running),
            state.weapon.reload_remaining,
            player.pitch,
            1,
            state
                .actors
                .iter()
                .flatten()
                .filter(|actor| actor.health > 0)
                .count() as u8,
            state.weapon.magazine,
            state.weapon.reserve,
            if effects.hint_ticks > 0 {
                effects.hint
            } else {
                0
            },
        ],
        flash: effects.flash,
        swing: effects.swing,
        bob: effects.bob,
        switching: state.switching,
        guard_impact: effects.guard_impact,
        actors,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{native_core::Input, native_player::PlayerInput};

    #[test]
    fn arsenal_hotfix_light_follows_confirmed_shots_and_expires_after_eight_ticks() {
        let mut lab = Lab::gunplay().unwrap();
        let mut view = Presentation::default();
        let now = Instant::now();
        view.step(&mut lab, TickInput::default(), now);
        assert_eq!(view.arsenal_shot_light(), 0.);
        let initial = lab.combat().snapshot().magazine;
        let mut input = TickInput::default();
        input.combat.fire = true;
        view.step(&mut lab, input, now);
        assert_eq!(lab.combat().snapshot().magazine, initial - 1);
        assert_eq!(view.arsenal_shot_light(), 1.);
        assert_eq!(view.arsenal_flash(Weapon::Pistol, false), 1.);
        assert_eq!(view.arsenal_flash(Weapon::Pistol, true), 0.35);
        assert_eq!(view.arsenal_flash(Weapon::Rifle, false), 0.);
        assert_eq!(view.arsenal_flash(Weapon::Knife, false), 0.);
        for remaining in (0..8).rev() {
            view.step(&mut lab, TickInput::default(), now);
            assert_eq!(view.arsenal_shot_light(), (remaining as f32 / 8.).powi(2));
            assert_eq!(
                view.arsenal_flash(Weapon::Pistol, false),
                view.arsenal_shot_light()
            );
        }
    }

    #[test]
    fn minimap_discovers_object_in_front_and_keeps_wall_occlusion() {
        let lab = Lab::gunplay().unwrap();
        let mut explored = [false; 48 * 48];
        let (width, _) = lab.map().dimensions();
        discover(lab.map(), lab.player().position, 0, 90.0, &mut explored);
        assert!(
            explored[7 * width + 4],
            "ammunition on the open approach is visible"
        );
        assert!(
            !explored[12 * width + 12],
            "ammunition behind the wall remains hidden"
        );
        let previously_seen = explored;
        discover(lab.map(), lab.player().position, 128, 90.0, &mut explored);
        assert!(previously_seen
            .iter()
            .zip(explored)
            .all(|(before, after)| !*before || after));
    }

    #[test]
    fn renders_and_consumes_combat_events_without_an_artifact() {
        let mut lab = Lab::gunplay().unwrap();
        let mut presentation = Presentation::default();
        let now = Instant::now();
        let size = (960, 540);
        let options = crate::hybrid::Options {
            minimap: true,
            effects: true,
            monochrome: false,
        };
        let mut pixels = Vec::new();
        let draw = |presentation: &mut Presentation, lab: &Lab, pixels: &mut Vec<u8>, now| {
            presentation
                .draw(
                    lab,
                    size,
                    960,
                    90.0,
                    options,
                    pixels,
                    |_| Some([0; 8]),
                    now,
                    false,
                    false,
                    (0.0, 0.0),
                    0.40,
                    false,
                    (0, 0),
                )
                .unwrap();
            assert_eq!(pixels.len(), 960 * 540 * 3);
        };
        let capture = |name, rgb: &[u8]| {
            if let Some(path) = std::env::var_os("AW_NATIVE_EVIDENCE_DIR") {
                let mut ppm = b"P6\n960 540\n255\n".to_vec();
                ppm.extend_from_slice(rgb);
                std::fs::write(std::path::PathBuf::from(path).join(name), ppm).unwrap();
            }
        };
        draw(&mut presentation, &lab, &mut pixels, now);
        assert!(pixels.chunks_exact(3).any(|pixel| pixel[0] != pixel[1]));
        capture("inicio.ppm", &pixels);
        let mut saved_hit = false;
        for tick in 1..100 {
            let stamp = now + std::time::Duration::from_millis(tick * 17);
            let view = lab.player();
            let (_, _, body, _) = lab.actors().next().unwrap();
            let yaw = (f64::from(body.center.y - view.position.y)
                .atan2(f64::from(body.center.x - view.position.x))
                * 256.0
                / std::f64::consts::TAU)
                .round() as i32 as u8;
            presentation.step(
                &mut lab,
                TickInput {
                    player: PlayerInput {
                        crouch: true,
                        yaw_delta: yaw.wrapping_sub(view.yaw) as i8,
                        ..PlayerInput::default()
                    },
                    combat: Input {
                        fire: tick > 2,
                        ..Input::default()
                    },
                    interact: false,
                },
                stamp,
            );
            if !saved_hit
                && presentation
                    .events()
                    .iter()
                    .any(|e| matches!(e, WorldEvent::Combat(Event::Damage { .. })))
            {
                assert!(presentation.feedback.visible_events()[2]);
                draw(&mut presentation, &lab, &mut pixels, stamp);
                capture("impacto.ppm", &pixels);
                saved_hit = true;
            }
        }
        assert!(saved_hit);
        assert!(lab.actors().any(|(_, _, _, hp)| hp == 0));
        assert!(lab.combat().snapshot().magazine < 6);
    }
}
