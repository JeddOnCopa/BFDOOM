use super::*;

#[path = "gpu_environment.rs"]
mod gpu_environment;
pub(super) use gpu_environment::dump_effective_config;
use bfsdl::{
    movement_config::MovementConfig,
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

pub(super) fn run(mut args: Args) -> Result<()> {
    if args.gpu_preview {
        return gpu_environment::run(args);
    }
    let movement = MovementConfig::load(args.movement_config.as_deref())?;
    let path = preferences_path();
    let mut nav = Navigation::default();
    if let Some(preferences) = path
        .as_ref()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|text| interface::Preferences::decode(&text))
    {
        nav.preferences = preferences;
    }
    nav.dispatch(Action::Play);
    // Navigation uses the existing 550 ms lab token. Native content is loaded by Lab.
    nav.dispatch(Action::Select(interface::Scenario::Genesis550));
    loop {
        let before = nav.preferences;
        nav.dispatch(Action::Loaded);
        let effect = run_session(&args, &mut nav, movement)?;
        if before != nav.preferences {
            save_preferences(path.as_deref(), nav.preferences);
            args.size = Some(nav.preferences.size());
            args.fps = Some(NativeFps::parse(Some(&nav.preferences.fps().to_string()))?);
            args.reduced_effects = nav.preferences.reduced_effects;
            args.layered_viewmodel = nav.preferences.layered_viewmodel;
        }
        match effect {
            Effect::Load(_) => continue,
            Effect::DropSession => return launcher(),
            _ => return Ok(()),
        }
    }
}

fn run_session(args: &Args, nav: &mut Navigation, movement: MovementConfig) -> Result<Effect> {
    let validation = validation_script(args);
    let mut active_end = None;
    let mut lab = Lab::gunplay_with_movement(movement)?;
    let mut presentation = Presentation::default();
    presentation.enable_anatomical_preview(args.anatomical_preview);
    if args.industrial_preview {
        presentation.set_graphics_profile(bfsdl::graphics_profile::GraphicsProfile::Industrial);
    }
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
    let mut skin_and_projection = Samples::default();
    let mut hand_raster = Samples::default();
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
        if args.seconds.is_none() && !matches!(nav.screen(), interface::Screen::Playing(_)) {
            let result = if matches!(nav.screen(), interface::Screen::Ended(_, _)) {
                lab.stats().summary()
            } else {
                String::new()
            };
            let effect = menu(&mut display, &mut events, nav, &result)?;
            if effect != Effect::ResumeInput {
                return Ok(effect);
            }
            state = InputState::default();
            packets.clear();
            controls = Controls::new(true);
            controls.focus(
                display.canvas.window().has_input_focus() || args.mouse_off,
                &mut packets,
            );
            bindings.reset();
            bindings.set_context_weapon(
                Some(lab.combat().weapon().weapon.slot() as u8),
                &mut controls,
                &mut packets,
            );
            sway = native::WeaponMotion::default();
            display.capture(controls.focused && !controls.paused && !args.mouse_off);
            previous = Instant::now();
            pacer = FramePacer::new(previous, args.fps.unwrap_or(NativeFps::Sixty));
            continue;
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
                    state.drain(&mut packets, lab.player().pitch)?;
                    controls.clamp_look_fraction(
                        lab.player()
                            .pitch
                            .saturating_add_signed(state.pitch)
                            .min(16),
                    );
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
            if controls.paused && args.seconds.is_none() {
                nav.dispatch(Action::Pause);
                state = InputState::default();
                packets.clear();
                bindings.reset();
                display.capture(false);
                break;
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

        if args.seconds.is_none() && !matches!(nav.screen(), interface::Screen::Playing(_)) {
            continue;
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
                presentation.step_with_look(
                    &mut lab,
                    state.next_tick(),
                    tick_started,
                    controls.look_fraction(),
                );
                simulation.push(tick_started.elapsed());
                if lab.outcome() != Outcome::Running {
                    display.capture(false);
                    active_end.get_or_insert_with(Instant::now);
                    nav.dispatch(Action::End(lab.outcome() == Outcome::Victory));
                    if args.seconds.is_none() {
                        continue 'session;
                    }
                    break;
                }
            }
        }

        if let Some(skipped) = (lab.outcome() == Outcome::Running)
            .then(|| pacer.poll(Instant::now()))
            .flatten()
        {
            dropped += skipped;
            let frame_started = Instant::now();
            presentation.draw_with_look(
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
                controls.look_fraction(),
            )?;
            raster.push(frame_started.elapsed());
            if args.anatomical_preview {
                let [skin, draw] = presentation.anatomy_times();
                skin_and_projection.push(skin);
                hand_raster.push(draw);
            }
            let capture = (frames == 0)
                .then_some(args.capture_frame.as_deref())
                .flatten();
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
    if args.anatomical_preview {
        skin_and_projection.report("skin_and_projection");
        hand_raster.report("hand_raster");
    }
    upload.report("texture_upload");
    present.report("sdl_present");
    if args.seconds.is_some() && frames == 0 {
        return Err("no frames presented".into());
    }
    Ok(Effect::Exit)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires SDL3 dummy or graphical video driver"]
    fn anatomical_arsenal_captures() -> Result<()> {
        use bfsdl::native_core::{Input, Weapon};
        let sdl = sdl3::init()?;
        let size = (960, 540);
        let window = sdl
            .video()?
            .window("Anatomical Ascension", 960, 540)
            .build()?;
        let mut display = Display {
            canvas: create_renderer(window, None)?,
            mouse: sdl.mouse(),
            captured: false,
        };
        let creator = display.canvas.texture_creator();
        let mut texture = creator.create_texture_streaming(PixelFormat::RGB24, 960, 540)?;
        let mut lab = Lab::gunplay()?;
        let mut presentation = Presentation::default();
        presentation.enable_anatomical_preview(true);
        presentation.set_graphics_profile(bfsdl::graphics_profile::GraphicsProfile::Industrial);
        let started = Instant::now();
        let mut tick = 0;
        let step = |lab: &mut Lab, presentation: &mut Presentation, tick: &mut u64, input| {
            *tick += 1;
            presentation.step(
                lab,
                input,
                started + Duration::from_nanos(*tick * 16_666_667),
            );
        };
        // Reuse the tested laboratory route to acquire the shotgun and its shells.
        for frame in 0..135 {
            let player = lab.player();
            let yaw = if frame < 64 {
                let (_, _, target, _) = lab.actors().next().unwrap();
                (f64::from(target.center.y - player.position.y)
                    .atan2(f64::from(target.center.x - player.position.x))
                    * 256.0
                    / std::f64::consts::TAU)
                    .round() as i32 as u8
            } else {
                0
            };
            step(
                &mut lab,
                &mut presentation,
                &mut tick,
                TickInput {
                    player: PlayerInput {
                        yaw_delta: yaw.wrapping_sub(player.yaw) as i8,
                        forward: frame >= 64,
                        sprint: (64..105).contains(&frame),
                        crouch: frame < 64,
                        ..PlayerInput::default()
                    },
                    combat: Input {
                        fire: (2..64).contains(&frame),
                        reload: frame == 100,
                        ..Input::default()
                    },
                    interact: false,
                },
            );
        }
        let evidence = std::env::var_os("AW_PRECISION_TEST_EVIDENCE").map(PathBuf::from);
        let mut pixels = Vec::new();
        for (name, weapon) in [
            ("pistol", Weapon::Pistol),
            ("rifle", Weapon::Rifle),
            ("shotgun", Weapon::Shotgun),
            ("knife", Weapon::Knife),
        ] {
            for stance in [false, true] {
                for frame in 0..35 {
                    step(
                        &mut lab,
                        &mut presentation,
                        &mut tick,
                        TickInput {
                            player: PlayerInput {
                                ads: stance && weapon != Weapon::Knife,
                                guard: stance && weapon == Weapon::Knife,
                                ..PlayerInput::default()
                            },
                            combat: Input {
                                select: (frame == 0 && !stance).then_some(weapon),
                                ..Input::default()
                            },
                            interact: false,
                        },
                    );
                }
                assert_eq!(lab.combat().weapon().weapon, weapon);
                assert_eq!(lab.player().ads, stance && weapon != Weapon::Knife);
                let label = if !stance {
                    "idle"
                } else if weapon == Weapon::Knife {
                    "guard"
                } else {
                    "ads"
                };
                let capture = evidence
                    .as_ref()
                    .map(|dir| dir.join(format!("anatomy-{name}-{label}.bmp")));
                presentation.draw(
                    &lab,
                    size,
                    960,
                    90.,
                    hybrid::Options {
                        minimap: true,
                        effects: true,
                        monochrome: false,
                    },
                    &mut pixels,
                    |ch| BASIC_FONTS.get(ch),
                    started + Duration::from_nanos(tick * 16_666_667),
                    false,
                    false,
                    (0., 0.),
                    0.,
                    false,
                    (0, 0),
                )?;
                assert!(display
                    .draw_pixels(&mut texture, &pixels, size, capture.as_deref())?
                    .is_some());
                println!("anatomical {name} {label}, slot={}", weapon.slot());
            }
        }
        Ok(())
    }

    #[test]
    #[ignore = "requires SDL3 dummy or graphical video driver"]
    fn precision_sdl_input_and_menu_evidence() {
        let sdl = sdl3::init().unwrap();
        let window = sdl
            .video()
            .unwrap()
            .window("Precision validation", 960, 540)
            .build()
            .unwrap();
        let window_id = window.id();
        let mut display = Display {
            canvas: create_renderer(window, None).unwrap(),
            mouse: sdl.mouse(),
            captured: false,
        };
        let mut events = sdl.event_pump().unwrap();
        let event = sdl.event().unwrap();
        let mut controls = Controls::new(true);
        let mut packets = Vec::new();
        controls.focus(true, &mut packets);
        let mut state = InputState::default();
        for (index, dx) in [0.125, 0.125, -0.0625, 64.0, 128.0, 64.0]
            .into_iter()
            .enumerate()
        {
            event
                .push_event(Event::MouseMotion {
                    timestamp: 0,
                    window_id,
                    which: 0,
                    mousestate: sdl3::mouse::MouseState::from_sdl_state(0),
                    x: 0.0,
                    y: 0.0,
                    xrel: dx,
                    yrel: 0.0,
                })
                .unwrap();
            let delivered: Vec<_> = events
                .poll_iter()
                .filter_map(|event| match event {
                    Event::MouseMotion {
                        xrel,
                        window_id: source,
                        ..
                    } if source == window_id => Some(xrel),
                    _ => None,
                })
                .collect();
            assert_eq!(delivered, [dx]);
            controls.relative(delivered[0], &mut packets);
            state.drain(&mut packets, 8).unwrap();
            println!(
                "relative sample={index} input={dx} yaw={} fraction={}",
                state.yaw,
                controls.look_fraction().0
            );
        }
        assert_eq!(state.yaw, 0);
        assert_eq!(controls.look_fraction().0, 0.1875);
        controls.pause(&mut packets);
        state.drain(&mut packets, 8).unwrap();
        assert_eq!(controls.look_fraction(), (0.0, 0.0));
        for (name, result) in [
            ("pause", None),
            ("victory-menu", Some(true)),
            ("defeat-menu", Some(false)),
        ] {
            let mut nav = Navigation::default();
            nav.dispatch(Action::Play);
            nav.dispatch(Action::Select(interface::Scenario::Genesis550));
            nav.dispatch(Action::Loaded);
            let text = if let Some(won) = result {
                nav.dispatch(Action::End(won));
                "Turns 7  Shots 5  Kills 2"
            } else {
                nav.dispatch(Action::Pause);
                ""
            };
            let capture = std::env::var_os("AW_PRECISION_TEST_EVIDENCE")
                .map(PathBuf::from)
                .map(|dir| dir.join(format!("{name}.bmp")));
            display
                .draw_menu_frame(&interface::menu_rows(&nav, text, None), capture.as_deref())
                .unwrap();
        }
    }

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
    fn original_bindings_start_slide_and_clear_holds_on_focus_loss() {
        let mut lab = Lab::gunplay_with_movement(MovementConfig::default()).unwrap();
        let mut bindings = load_bindings(None).unwrap();
        let mut controls = Controls::new(true);
        let mut packets = Vec::new();
        let mut state = InputState::default();
        controls.focus(true, &mut packets);
        for key in ["w", "left shift"] {
            bindings.event(key, true, &mut controls, &mut packets, true, true);
        }
        state.drain(&mut packets, lab.player().pitch).unwrap();
        lab.step(state.next_tick(), |_| {});
        assert!(lab.player().sprint);
        bindings.event("c", true, &mut controls, &mut packets, true, true);
        state.drain(&mut packets, lab.player().pitch).unwrap();
        lab.step(state.next_tick(), |_| {});
        assert_eq!(lab.player().slide, 13);
        controls.focus(false, &mut packets);
        bindings.reset();
        state.drain(&mut packets, lab.player().pitch).unwrap();
        let input = state.next_tick().player;
        assert!(!input.forward && !input.sprint && !input.crouch);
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
