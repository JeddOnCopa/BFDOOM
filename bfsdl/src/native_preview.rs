use super::*;
use bfsdl::{
    native_core::{Input as CombatInput, Weapon},
    native_player::PlayerInput,
    native_presentation::Presentation,
    native_world::{Lab, Outcome, TickInput},
};

#[derive(Default)]
struct InputState {
    motion: u8,
    stance: u8,
    edges: u8,
    firing: bool,
    yaw: i8,
    pitch: i8,
}

impl InputState {
    /// Uses the transport already emitted by Controls and Bindings, without a VM.
    fn drain(&mut self, packets: &mut Vec<u8>, pitch: u8) -> Result<()> {
        let mut stream = packets.drain(..);
        while let Some(opcode) = stream.next() {
            let byte = || "truncated native controls packet";
            match opcode {
                129 => self.motion = stream.next().ok_or_else(byte)?,
                130 => {
                    self.yaw = self.yaw.wrapping_add(stream.next().ok_or_else(byte)? as i8);
                    stream.next().ok_or_else(byte)?;
                }
                131 => self.firing = stream.next().ok_or_else(byte)? != 0,
                132 => self.edges |= stream.next().ok_or_else(byte)?,
                134 => *self = Self::default(),
                137 => self.stance = stream.next().ok_or_else(byte)?,
                138 => {
                    let code = stream.next().ok_or_else(byte)?;
                    let delta = if code <= 8 {
                        -(code as i8)
                    } else {
                        code as i8 - 8
                    };
                    self.pitch = (pitch as i8 + self.pitch + delta).clamp(0, 16) - pitch as i8;
                }
                _ => return Err(format!("unexpected native controls packet {opcode}").into()),
            }
        }
        Ok(())
    }

    fn next_tick(&mut self) -> TickInput {
        let motion = |bit| self.motion & bit != 0u8;
        let stance = |bit| self.stance & bit != 0u8;
        let edges = std::mem::take(&mut self.edges);
        let select = [
            (8, Weapon::Pistol),
            (16, Weapon::Shotgun),
            (32, Weapon::Knife),
            (128, Weapon::Rifle),
        ]
        .into_iter()
        .find_map(|(bit, weapon)| (edges & bit != 0).then_some(weapon));
        TickInput {
            player: PlayerInput {
                forward: motion(1),
                back: motion(2),
                left: motion(4),
                right: motion(8),
                turn_left: motion(16),
                turn_right: motion(32),
                sprint: stance(4),
                crouch: stance(2),
                ads: stance(8),
                guard: stance(1),
                jump: edges & 64 != 0,
                yaw_delta: std::mem::take(&mut self.yaw),
                pitch_delta: std::mem::take(&mut self.pitch),
                ..PlayerInput::default()
            },
            combat: CombatInput {
                fire: self.firing || edges & 1 != 0,
                reload: edges & 2 != 0,
                select,
                ..CombatInput::default()
            },
            interact: edges & 4 != 0,
        }
    }
}

pub(super) fn run(args: Args) -> Result<()> {
    let validation = validation_script(&args);
    let mut lab = Lab::gunplay()?;
    let mut active_end = None;
    let mut evidence: Vec<(u8, std::path::PathBuf)> = Vec::new();
    let mut captured = 0u8;
    let capture_dir = if validation {
        std::env::var_os("AW_SDL_CAPTURES").map(PathBuf::from)
    } else {
        None
    };

    let mut presentation = Presentation::default();
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let mut window = video
        .window("Arithmetic Warfare", 1000, 580)
        .resizable()
        .position_centered()
        .build()?;
    let mut fullscreen = args.fullscreen;
    if fullscreen {
        window.set_fullscreen(true)?;
    }
    let size = args.size.unwrap_or((960, 540));
    let mut fov = args.fov.unwrap_or(90.0);
    let rays = args.rays.unwrap_or(size.0);
    native::Lens::new(size, rays, fov)?;

    let mut controls = Controls::new(true);
    let mut packets = Vec::new();
    controls.focus(window.has_input_focus() || args.mouse_off, &mut packets);
    let mut bindings = load_bindings(args.bindings.as_deref())?;
    bindings.set_context_weapon(Some(0), &mut controls, &mut packets);
    let mut display = Display {
        canvas: create_renderer(window, None)?,
        mouse: sdl.mouse(),
        captured: false,
    };
    display.capture(controls.focused && !args.mouse_off);
    let creator = display.canvas.texture_creator();
    let mut texture =
        creator.create_texture_streaming(PixelFormat::RGB24, size.0 as u32, size.1 as u32)?;
    texture.set_scale_mode(ScaleMode::Nearest);
    let mut events = sdl.event_pump()?;
    let mut state = InputState::default();
    let mut options = hybrid::Options {
        minimap: true,
        effects: !args.reduced_effects,
        monochrome: args.monochrome,
    };
    let mut hitboxes = false;
    let mut sway = native::WeaponMotion::default();
    let started = Instant::now();
    let mut previous = started;
    let mut clock = Clock::default();
    let mut pacer = FramePacer::new(started, args.fps.unwrap_or(NativeFps::Sixty));
    let (mut frames, mut dropped) = (0, 0);
    let mut pixels = Vec::new();
    let (mut simulation, mut raster, mut total, mut upload, mut present) = (
        Samples::default(),
        Samples::default(),
        Samples::default(),
        Samples::default(),
        Samples::default(),
    );

    'session: loop {
        let now = Instant::now();
        if args
            .seconds
            .is_some_and(|seconds| now.duration_since(started).as_secs() >= seconds)
        {
            break;
        }
        for event in events.poll_iter() {
            let was_paused = controls.paused;
            let was_focused = controls.focused;
            match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: WindowEvent::CloseRequested,
                    ..
                }
                | Event::KeyDown {
                    keycode: Some(Keycode::X),
                    ..
                } => break 'session,
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => controls.focus(true, &mut packets),
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => controls.focus(false, &mut packets),
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => match key {
                    Keycode::Escape if controls.focused => controls.pause(&mut packets),
                    Keycode::F6 | Keycode::F7 => fov = native::step_fov(fov, key == Keycode::F7),
                    Keycode::F8 => hitboxes = !hitboxes,
                    Keycode::M => options.minimap = !options.minimap,
                    Keycode::F11 => {
                        fullscreen = !fullscreen;
                        display.canvas.window_mut().set_fullscreen(fullscreen)?;
                    }
                    _ => bindings.event(&key.name(), true, &mut controls, &mut packets, true, true),
                },
                Event::KeyUp {
                    keycode: Some(key), ..
                } => bindings.event(&key.name(), false, &mut controls, &mut packets, true, true),
                Event::MouseMotion { xrel, yrel, .. } if display.captured => {
                    let scale = 1.0 - presentation.ads() as f32 * 0.35;
                    let x = xrel * args.sensitivity_x.unwrap_or(1.0) * scale;
                    let y = yrel
                        * args.sensitivity_y.unwrap_or(0.12)
                        * scale
                        * if args.invert_y { -1.0 } else { 1.0 };
                    controls.relative(x, &mut packets);
                    controls.vertical(y, &mut packets);
                    if options.effects {
                        sway.push(x, y / 0.12, now);
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } if display.captured => {
                    if let Some(source) = mouse_binding(mouse_btn) {
                        bindings.event(source, true, &mut controls, &mut packets, true, true);
                    }
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    if let Some(source) = mouse_binding(mouse_btn) {
                        bindings.event(source, false, &mut controls, &mut packets, true, true);
                    }
                }
                _ => {}
            }
            if was_paused != controls.paused || was_focused != controls.focused {
                bindings.reset();
                sway = native::WeaponMotion::default();
                display.capture(
                    controls.focused
                        && !controls.paused
                        && !args.mouse_off
                        && lab.outcome() == Outcome::Running,
                );
            }
        }

        state.drain(&mut packets, lab.player().pitch)?;
        let elapsed = now.duration_since(previous);
        previous = now;
        if !controls.paused && lab.outcome() == Outcome::Running {
            let due = clock.add(elapsed);
            for _ in 0..due {
                let slot = lab.combat().weapon().weapon.slot() as u8;
                bindings.set_context_weapon(Some(slot), &mut controls, &mut packets);
                state.drain(&mut packets, lab.player().pitch)?;
                let tick_started = Instant::now();
                if validation {
                    packets.extend(validation_input(lab.combat().snapshot().tick));
                    state.drain(&mut packets, lab.player().pitch)?;
                }
                presentation.step(&mut lab, state.next_tick(), tick_started);
                if let Some(directory) = &capture_dir {
                    use bfsdl::{native_core::Event as CombatEvent, native_world::WorldEvent};
                    for event in presentation.events() {
                        let (bit, name) = match event {
                            WorldEvent::Combat(CombatEvent::Damage { .. }) => (1, "hit.bmp"),
                            WorldEvent::PlayerDamaged { .. }
                                if lab.combat().snapshot().health == 1 =>
                            {
                                (2, "critical.bmp")
                            }
                            WorldEvent::PlayerDamaged { .. } => (4, "damage.bmp"),
                            WorldEvent::Collected(_) => (8, "pickup.bmp"),
                            WorldEvent::DoorOpened { .. } => (16, "door.bmp"),
                            _ => continue,
                        };
                        if captured & bit == 0 {
                            captured |= bit;
                            evidence.push((bit, directory.join(name)));
                        }
                    }
                }
                simulation.push(tick_started.elapsed());
                if lab.outcome() != Outcome::Running {
                    active_end.get_or_insert_with(Instant::now);
                    display.capture(false);
                    display.canvas.window_mut().set_title(match lab.outcome() {
                        Outcome::Victory => "Arithmetic Warfare - Victory",
                        _ => "Arithmetic Warfare - Defeat",
                    })?;
                    break;
                }
            }
        }

        if let Some(skipped) = (lab.outcome() == Outcome::Running || !evidence.is_empty())
            .then(|| pacer.poll(Instant::now()))
            .flatten()
        {
            dropped += skipped;
            let frame_started = Instant::now();
            presentation.draw(
                &lab,
                size,
                rays,
                fov,
                options,
                &mut pixels,
                |ch| BASIC_FONTS.get(ch),
                frame_started,
                controls.paused,
                hitboxes,
                sway.sample(frame_started),
                args.weapon_vibration.unwrap_or(0.40),
                args.layered_viewmodel,
                (state.yaw, state.pitch),
            )?;
            raster.push(frame_started.elapsed());
            let dynamic_capture = evidence.pop();
            let capture = (frames == 0)
                .then_some(args.capture_frame.as_deref())
                .flatten()
                .or_else(|| dynamic_capture.as_ref().map(|(_, path)| path.as_path()));
            if let Some((uploaded, presented)) =
                display.draw_pixels(&mut texture, &pixels, size, capture)?
            {
                frames += 1;
                upload.push(uploaded);
                present.push(presented);
                total.push(frame_started.elapsed());
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    let elapsed = active_end
        .unwrap_or_else(Instant::now)
        .duration_since(started)
        .as_secs_f64();
    eprintln!("core=rust-lab active_seconds={elapsed:.3} frames={frames} fps={:.2} ticks={} dropped_frames={dropped} dropped_wall_ticks={} outcome={:?}",
        frames as f64 / elapsed.max(f64::EPSILON), lab.combat().snapshot().tick, clock.dropped(), lab.outcome());
    simulation.report("native_simulation");
    raster.report("native_render");
    total.report("frame_total");
    upload.report("texture_upload");
    present.report("sdl_present");
    if args.seconds.is_some() && frames == 0 {
        return Err("no frames presented".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires SDL3 and a graphical or dummy video driver"]
    fn native_preview_presents_without_a_brainfuck_artifact() {
        run(Args {
            native_core_preview: true,
            native: true,
            seconds: Some(1),
            mouse_off: true,
            size: Some((320, 200)),
            ..Args::default()
        })
        .unwrap();
    }

    #[test]
    fn bindings_packets_are_consumed_without_vm() {
        let mut state = InputState::default();
        state
            .drain(
                &mut vec![129, 5, 137, 4, 130, 253, 255, 138, 9, 132, 128, 131, 1],
                8,
            )
            .unwrap();
        let input = state.next_tick();
        assert!(
            input.player.forward && input.player.left && input.player.sprint && input.combat.fire
        );
        assert_eq!(
            (
                input.player.yaw_delta,
                input.player.pitch_delta,
                input.combat.select
            ),
            (-3, 1, Some(Weapon::Rifle))
        );
        assert!(state.next_tick().combat.select.is_none());
        state.drain(&mut vec![134], 8).unwrap();
        assert!(!state.next_tick().combat.fire);
    }
}
