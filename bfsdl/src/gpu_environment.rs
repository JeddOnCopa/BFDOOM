//! SDL GPU path used only by the native laboratory environment preview.
use super::*;

#[path = "gpu_arsenal.rs"]
mod arsenal;
#[path = "gpu_submission.rs"]
mod submission;
use bfsdl::{
    gpu_scene::{self, Environment},
    industrial::Surface,
};
use sdl3::{
    gpu::*,
    properties::{Properties, Setter},
};
use submission::Pending;

struct Scene {
    geometry: Environment,
    buffer: Buffer,
    atlas: sdl3::gpu::Texture<'static>,
    sampler: Sampler,
    pipeline: GraphicsPipeline,
    encode: bool,
}

impl Scene {
    fn new(
        gpu: &sdl3::gpu::Device,
        window: &sdl3::video::Window,
        map: &bfsdl::native_map::Map,
        combat_vfx: bool,
        environmental: Option<&std::path::Path>,
    ) -> Result<Self> {
        let start = Instant::now();
        let geometry = if let Some(path) = environmental {
            let mesh = bfsdl::environmental_scene::StaticScene::load(path)?;
            eprintln!(
                "environmental_objects={} environmental_bounds={:?}",
                mesh.objects.len(),
                mesh.bounds
            );
            Environment {
                fixed: 0..mesh.vertices.len() as u32,
                vertices: mesh.vertices,
                doors: Vec::new(),
            }
        } else {
            Environment::from_map(map)
        };
        let target = gpu.get_swapchain_texture_format(window);
        let encode = !matches!(
            target,
            TextureFormat::R8g8b8a8UnormSrgb | TextureFormat::B8g8r8a8UnormSrgb
        );
        let vs = gpu
            .create_shader()
            .with_code(
                ShaderFormat::DXBC,
                if combat_vfx {
                    include_bytes!("../assets/gpu/combat_industrial.vert.dxbc")
                } else {
                    include_bytes!("../assets/gpu/industrial.vert.dxbc")
                },
                ShaderStage::Vertex,
            )
            .with_entrypoint(c"VSMain")
            .with_uniform_buffers(1)
            .build()?;
        let ps = gpu
            .create_shader()
            .with_code(
                ShaderFormat::DXBC,
                if combat_vfx {
                    include_bytes!("../assets/gpu/combat_industrial.frag.dxbc")
                } else {
                    include_bytes!("../assets/gpu/industrial.frag.dxbc")
                },
                ShaderStage::Fragment,
            )
            .with_entrypoint(c"PSMain")
            .with_samplers(1)
            .build()?;
        let pipeline = gpu
            .create_graphics_pipeline()
            .with_vertex_shader(&vs)
            .with_fragment_shader(&ps)
            .with_primitive_type(PrimitiveType::TriangleList)
            .with_vertex_input_state(
                VertexInputState::new()
                    .with_vertex_buffer_descriptions(&[VertexBufferDescription::new()
                        .with_slot(0)
                        .with_pitch(24)
                        .with_input_rate(VertexInputRate::Vertex)])
                    .with_vertex_attributes(&[
                        VertexAttribute::new()
                            .with_format(VertexElementFormat::Float3)
                            .with_location(0)
                            .with_buffer_slot(0),
                        VertexAttribute::new()
                            .with_format(VertexElementFormat::Float3)
                            .with_location(1)
                            .with_buffer_slot(0)
                            .with_offset(12),
                    ]),
            )
            .with_rasterizer_state(
                RasterizerState::new()
                    .with_fill_mode(FillMode::Fill)
                    .with_cull_mode(CullMode::None),
            )
            .with_depth_stencil_state(
                DepthStencilState::new()
                    .with_enable_depth_test(true)
                    .with_enable_depth_write(true)
                    .with_compare_op(CompareOp::Less),
            )
            .with_target_info(
                GraphicsPipelineTargetInfo::new()
                    .with_color_target_descriptions(&[
                        ColorTargetDescription::new().with_format(target)
                    ])
                    .with_has_depth_stencil_target(true)
                    .with_depth_stencil_format(TextureFormat::D16Unorm),
            )
            .build()?;
        let atlas = gpu.create_texture(
            TextureCreateInfo::new()
                .with_type(TextureType::_2DArray)
                .with_width(128)
                .with_height(128)
                .with_layer_count_or_depth(Surface::ALL.len() as u32)
                .with_num_levels(3)
                .with_format(TextureFormat::R8g8b8a8UnormSrgb)
                .with_usage(TextureUsage::SAMPLER),
        )?;
        let sampler = gpu.create_sampler(
            SamplerCreateInfo::new()
                .with_min_filter(Filter::Nearest)
                .with_mag_filter(Filter::Nearest)
                .with_mipmap_mode(SamplerMipmapMode::Nearest)
                .with_address_mode_u(SamplerAddressMode::Repeat)
                .with_address_mode_v(SamplerAddressMode::Repeat)
                .with_max_lod(2.),
        )?;
        let vbytes = (geometry.vertices.len() * 24) as u32;
        let buffer = gpu
            .create_buffer()
            .with_size(vbytes)
            .with_usage(BufferUsageFlags::VERTEX)
            .build()?;
        let vertices = gpu
            .create_transfer_buffer()
            .with_size(vbytes)
            .with_usage(TransferBufferUsage::UPLOAD)
            .build()?;
        let mut vm = vertices.map::<[f32; 6]>(gpu, false);
        vm.mem_mut().copy_from_slice(&geometry.vertices);
        vm.unmap();

        const MIPS: [u32; 3] = [128, 64, 32];
        let bytes = Surface::ALL.len() as u32 * MIPS.iter().map(|s| s * s * 4).sum::<u32>();
        let pixels = gpu
            .create_transfer_buffer()
            .with_size(bytes)
            .with_usage(TransferBufferUsage::UPLOAD)
            .build()?;
        let mut pm = pixels.map::<u8>(gpu, false);
        let mut regions = Vec::new();
        let mut offset = 0;
        for (layer, surface) in Surface::ALL.into_iter().enumerate() {
            for (mip, size) in MIPS.into_iter().enumerate() {
                regions.push((offset, layer as u32, mip as u32, size));
                for y in 0..size {
                    for x in 0..size {
                        let pixel = surface.sample(
                            x as f64 / size as f64,
                            y as f64 / size as f64,
                            (1 << mip) as f64,
                        );
                        let i = offset as usize;
                        pm.mem_mut()[i..i + 4]
                            .copy_from_slice(&[pixel[0], pixel[1], pixel[2], 255]);
                        offset += 4;
                    }
                }
            }
        }
        pm.unmap();
        eprintln!(
            "gpu_prepare_cpu_us={} vertices={} vertex_bytes={vbytes} texture_bytes={bytes}",
            start.elapsed().as_micros(),
            geometry.vertices.len()
        );
        let start = Instant::now();
        let command = gpu.acquire_command_buffer()?;
        let copy = match gpu.begin_copy_pass(&command) {
            Ok(pass) => pass,
            Err(error) => {
                submission::cancel(command)?;
                return Err(error.into());
            }
        };
        copy.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&vertices),
            BufferRegion::new().with_buffer(&buffer).with_size(vbytes),
            false,
        );
        for (offset, layer, mip, size) in regions {
            copy.upload_to_gpu_texture(
                TextureTransferInfo::new()
                    .with_transfer_buffer(&pixels)
                    .with_offset(offset),
                TextureRegion::new()
                    .with_texture(&atlas)
                    .with_width(size)
                    .with_height(size)
                    .with_depth(1)
                    .with_layer(layer)
                    .with_mip_level(mip),
                false,
            );
        }
        gpu.end_copy_pass(copy);
        let encoded = start.elapsed();
        Pending::submit(gpu, command)?.finish()?;
        eprintln!(
            "gpu_upload_encode_cpu_us={} gpu_upload_submit_wait_cpu_us={}",
            encoded.as_micros(),
            (start.elapsed() - encoded).as_micros()
        );
        Ok(Self {
            geometry,
            buffer,
            atlas,
            sampler,
            pipeline,
            encode,
        })
    }

    fn draw(&self, pass: &RenderPass, map: &bfsdl::native_map::Map) {
        pass.bind_graphics_pipeline(&self.pipeline);
        pass.bind_vertex_buffers(0, &[BufferBinding::new().with_buffer(&self.buffer)]);
        pass.bind_fragment_samplers(
            0,
            &[TextureSamplerBinding::new()
                .with_texture(&self.atlas)
                .with_sampler(&self.sampler)],
        );
        for range in self.geometry.visible(map) {
            pass.draw_primitives(
                (range.end - range.start) as usize,
                1,
                range.start as usize,
                0,
            );
        }
    }
}

type Loaded<T> = bfsdl::settings::Loaded<T>;
struct SessionSettings {
    environment: Loaded<bfsdl::environment_config::EnvironmentConfig>,
    enemies: Loaded<bfsdl::enemy_config::Config>,
    health: Loaded<bfsdl::regen_health::Config>,
    identity: Loaded<bfsdl::identity_config::Config>,
    movement: Loaded<bfsdl::movement_config::MovementConfig>,
}
impl SessionSettings {
    fn load(args: &Args) -> Result<Self> {
        use bfsdl::{
            environment_config::EnvironmentConfig, movement_config::MovementConfig, settings::load,
        };
        let dir = std::env::current_exe()?.with_file_name("config");
        let settings = Self {
            environment: load(
                &dir,
                args.environment_config.as_deref(),
                "environment.toml",
                include_str!("../../config/environment.toml"),
                EnvironmentConfig::parse,
            )?,
            enemies: load(
                &dir,
                args.enemy_config.as_deref(),
                "enemies.toml",
                include_str!("../../config/enemies.toml"),
                bfsdl::enemy_config::Config::parse,
            )?,
            health: load(
                &dir,
                args.health_config.as_deref(),
                "health.toml",
                include_str!("../../config/health.toml"),
                bfsdl::regen_health::Config::parse,
            )?,
            identity: load(
                &dir,
                args.identity_config.as_deref(),
                "combat-identity.toml",
                include_str!("../../config/combat-identity.toml"),
                bfsdl::identity_config::Config::parse,
            )?,
            movement: load(
                &dir,
                args.movement_config.as_deref(),
                "movement.toml",
                include_str!("../../config/movement.default.toml"),
                MovementConfig::parse,
            )?,
        };
        if args.compiler_combat_lab
            && settings.enemies.value.compiler.height > settings.environment.value.ceiling_units()
        {
            return Err("THE COMPILER supera el techo del perfil".into());
        }
        Ok(settings)
    }

    fn configure(&self, lab: &mut bfsdl::native_world::Lab) {
        lab.configure_environment(self.environment.value);
        lab.configure_enemies(self.enemies.value);
        lab.enable_regeneration(self.health.value);
    }
}

pub(crate) fn dump_effective_config(args: &Args) -> Result<()> {
    use bfsdl::settings::diagnostic;
    let c = SessionSettings::load(args)?;
    let graphics = bfsdl::combat_vfx::Config::load(args.graphics_config.as_deref())
        .map_err(|e| e.to_string())?;
    let graphics_source = args
        .graphics_config
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "interno".into());
    let r = args.reduced_effects || graphics.reduced;
    let mode = if args.compiler_combat_lab {
        "compiler_combat_lab"
    } else if args.gpu_exploration {
        "exploration"
    } else {
        "combat_identity"
    };
    println!("schema_version = 1\nprofile = {mode:?}\nsimulation_hz = 60\nreduced_effects = {r}");
    println!(
        "ceiling_percent = {}\nceiling_units_256 = {}",
        c.environment.value.0,
        c.environment.value.ceiling_units()
    );
    println!(
        "regen_delay_ticks = {}\nregen_duration_ticks = {}",
        c.health.value.delay, c.health.value.duration
    );
    println!(
        "not_applicable = [\"THE COMPILER: progresión de campaña reservada\", \"Detección y búsqueda: solo Sentinel\"]"
    );
    for value in [
        diagnostic("enemies", &c.enemies),
        diagnostic("health", &c.health),
        diagnostic("environment", &c.environment),
        diagnostic("movement", &c.movement),
        diagnostic("combat_identity", &c.identity),
        format!("graphics [{graphics_source}] = {graphics:?}"),
    ] {
        println!("[[configuration]]\nsummary = {value:?}");
    }
    Ok(())
}

pub(super) fn run(mut args: Args) -> Result<()> {
    let initialization = args.gpu_timing.then(Instant::now);
    let collect_timing = args.gpu_timing || args.compiler_combat_lab;
    use bfsdl::native_presentation::Presentation;
    use bfsdl::native_world::{Lab, Outcome};
    if args.combat_identity {
        native::hostility::validate_enemy_rigs()?;
        eprintln!("gpu_enemy_rig=AWS1 skinning=cpu");
    }
    let settings = if args.combat_identity {
        Some(SessionSettings::load(&args)?)
    } else {
        None
    };
    let movement = if let Some(settings) = &settings {
        settings.movement.value
    } else {
        bfsdl::movement_config::MovementConfig::load(args.movement_config.as_deref())?
    };
    let ballistic = args
        .ballistic_combat_lab
        .then(|| load_ballistic_config(&args))
        .transpose()?;
    if ballistic.is_some()
        && settings
            .as_ref()
            .is_some_and(|s| s.health.value.maximum != 100)
    {
        return Err("El laboratorio balistico requiere 100 HP de jugador".into());
    }
    let new_lab = || {
        if let Some(profile) = &ballistic {
            if args.ballistic_compiler {
                Lab::ballistic_compiler_lab(movement, profile.value, args.ballistic_mp5)
            } else {
                let mut lab = Lab::ballistic_lab(movement, profile.value, args.ballistic_mp5)?;
                if args.ballistic_armed {
                    lab.enable_ballistic_armed_stalker();
                }
                Ok(lab)
            }
        } else if args.compiler_combat_lab {
            Lab::compiler_lab(movement)
        } else if args.gpu_exploration {
            Lab::exploration(movement)
        } else {
            Lab::gunplay_with_movement(movement)
        }
    };
    let mut lab = new_lab()?;
    lab.ballistic_timing(args.gpu_timing);
    if let Some(settings) = &settings {
        settings.configure(&mut lab);
        let ceiling = settings.environment.value;
        eprintln!(
            "gpu_ceiling_percent={} gpu_ceiling_units={}",
            ceiling.0,
            ceiling.ceiling_units()
        );
    }
    let identity = settings
        .as_ref()
        .map_or_else(bfsdl::identity_config::Config::default, |s| {
            s.identity.value
        });
    let maximum = settings.as_ref().map_or(100, |s| s.health.value.maximum);
    let mut effects = if args.combat_vfx {
        let mut config = bfsdl::combat_vfx::Config::load(args.graphics_config.as_deref())
            .map_err(|error| error.to_string())?;
        args.reduced_effects |= config.reduced;
        config.reduced = args.reduced_effects;
        lab.enable_surface_feedback();
        Some(bfsdl::combat_vfx::Effects::new(config))
    } else {
        None
    };
    #[cfg(feature = "hitmarker-validation")]
    let mut validation = hitmarker_validation::Session::load(&mut lab)?;
    let mut presentation = Presentation::default();
    presentation.configure_identity_feedback(
        identity.visual.damage_ticks,
        identity.visual.critical,
        maximum,
    );
    let mut actors = args.hostility_ascension.then(|| {
        let mut actors = native::hostility::GpuActors::default();
        actors.config = identity.animations;
        actors
    });
    let mut actors_peak = 0;
    let mut terminal_seen = false;
    let mut death_started = None;
    let mut restarts = 0;
    let mut prior_dropped_ticks = 0_u128;
    let size = args.size.unwrap_or((960, 540));
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video
        .window(
            "Arithmetic Warfare — GPU environment preview",
            size.0 as u32,
            size.1 as u32,
        )
        .build()?;
    let properties = Properties::new()?;
    properties.set("SDL.gpu.device.create.name", "direct3d12")?;
    properties.set("SDL.gpu.device.create.shaders.dxbc", true)?;
    let gpu = sdl3::gpu::Device::new_with_properties(properties)?.with_window(&window)?;
    submission::limit_frames(&gpu)?;
    if args.compiler_combat_lab {
        eprintln!("compiler_gpu_device=direct3d12");
    }
    let (width, height) = window.size_in_pixels();
    let mut depth = gpu.create_texture(
        TextureCreateInfo::new()
            .with_type(TextureType::_2D)
            .with_width(width)
            .with_height(height)
            .with_layer_count_or_depth(1)
            .with_num_levels(1)
            .with_format(TextureFormat::D16Unorm)
            .with_usage(TextureUsage::DEPTH_STENCIL_TARGET),
    )?;
    let scene = Scene::new(
        &gpu,
        &window,
        lab.map(),
        args.combat_vfx,
        args.environmental_preview.as_deref(),
    )?;
    let mut arsenal = args
        .gpu_arsenal
        .then(|| {
            arsenal::Arsenal::new(
                &gpu,
                &window,
                args.arsenal_ascension,
                args.combat_vfx,
                args.combat_identity && !args.enemy_material_reference,
                args.ballistic_combat_lab,
            )
        })
        .transpose()?;
    let mut sway = native::WeaponMotion::default();
    let mouse = sdl.mouse();
    let mut events = sdl.event_pump()?;
    let mut controls = Controls::new(true);
    let mut packets = Vec::new();
    let mut bindings = load_bindings(args.bindings.as_deref())?;
    bindings.set_context_weapon(Some(0), &mut controls, &mut packets);
    let mut state = InputState::default();
    controls.focus(window.has_input_focus() || args.mouse_off, &mut packets);
    mouse.set_relative_mouse_mode(&window, controls.focused && !args.mouse_off);
    let mut fov = args.fov.unwrap_or(90.);
    let started = Instant::now();
    let mut previous = started;
    let mut clock = Clock::default();
    let mut pacer = FramePacer::new(started, args.fps.unwrap_or(NativeFps::Sixty));
    let mut input_time = Samples::default();
    let mut effects_time = Samples::default();
    let mut fence_time = Samples::default();
    let mut submit_interval = Samples::default();
    let mut last_submit = None::<Instant>;
    let mut fence_started = None::<Instant>;
    let mut deadline_misses = 0;
    let mut swapchain_misses = 0;
    let mut fences_submitted = 0;
    let mut fences_completed = 0;
    let mut simulated = Samples::default();
    let mut ballistic_sweeps = Samples::default();
    let mut ballistic_tracers = Samples::default();
    let mut actors_prepared = Samples::default();
    let mut compiler_rig = Samples::default();
    let mut compiler_skin = Samples::default();
    let mut encoded = Samples::default();
    let mut submitted = Samples::default();
    let mut acquired = Samples::default();
    let mut pending: Option<Pending<'_>> = None;
    let mut peak_pending = 0;
    let mut gpu_busy_frames = 0;
    let mut frames = 0;
    let mut skipped_frames = 0;
    let mut arsenal_slots = 0u8;
    let mut arsenal_ads = 0u8;
    let mut arsenal_lit = 0u8;
    let mut pending_ballistic_rifle = None;
    'session: loop {
        let now = Instant::now();
        if args
            .seconds
            .is_some_and(|limit| now.duration_since(started).as_secs() >= limit)
        {
            break;
        }
        let input_start = args.gpu_timing.then(Instant::now);
        for event in events.poll_iter() {
            let reset = match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: WindowEvent::CloseRequested,
                    ..
                }
                | Event::KeyDown {
                    keycode: Some(Keycode::X),
                    ..
                } => break 'session,
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    repeat: false,
                    ..
                } if args.hostility_ascension
                    && (lab.outcome() != Outcome::Running || controls.paused) =>
                {
                    lab = new_lab()?;
                    lab.ballistic_timing(args.gpu_timing);
                    lab.enable_surface_feedback();
                    if let Some(settings) = &settings {
                        settings.configure(&mut lab);
                    }
                    if let Some(fx) = &mut effects {
                        *fx = bfsdl::combat_vfx::Effects::new(fx.config);
                    }
                    if let Some(actors) = &mut actors {
                        *actors = Default::default();
                        actors.config = identity.animations;
                    }
                    presentation = Presentation::default();
                    presentation.configure_identity_feedback(
                        identity.visual.damage_ticks,
                        identity.visual.critical,
                        maximum,
                    );
                    death_started = None;
                    prior_dropped_ticks = prior_dropped_ticks.saturating_add(clock.dropped());
                    clock = Clock::default();
                    state = InputState::default();
                    controls = Controls::new(true);
                    packets.clear();
                    controls.focus(window.has_input_focus() || args.mouse_off, &mut packets);
                    restarts += 1;
                    true
                }
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => {
                    controls.focus(false, &mut packets);
                    true
                }
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => {
                    controls.focus(true, &mut packets);
                    true
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    repeat: false,
                    ..
                } if args.gpu_exploration => break 'session,
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    repeat: false,
                    ..
                } if controls.focused => {
                    controls.pause(&mut packets);
                    if args.compiler_combat_lab {
                        eprintln!(
                            "compiler_pause={} tick={}",
                            controls.paused,
                            lab.combat().snapshot().tick
                        );
                    }
                    true
                }
                Event::KeyDown {
                    keycode: Some(key @ (Keycode::F6 | Keycode::F7)),
                    repeat: false,
                    ..
                } => {
                    fov = native::step_fov(fov, key == Keycode::F7);
                    false
                }
                Event::MouseMotion { xrel, yrel, .. } if !args.mouse_off => {
                    let scale = 1. - presentation.ads() as f32 * 0.35;
                    let x = xrel * args.sensitivity_x.unwrap_or(1.) * scale;
                    let y = yrel
                        * args.sensitivity_y.unwrap_or(0.12)
                        * scale
                        * if args.invert_y { -1. } else { 1. };
                    controls.relative(x, &mut packets);
                    controls.vertical(y, &mut packets);
                    if arsenal.is_some()
                        && !args.reduced_effects
                        && controls.focused
                        && !controls.paused
                    {
                        sway.push(x, y / 0.12, now);
                    }
                    state.drain(&mut packets, lab.player().pitch)?;
                    controls.clamp_look_fraction(
                        lab.player()
                            .pitch
                            .saturating_add_signed(state.pitch)
                            .min(16),
                    );
                    false
                }
                Event::MouseButtonDown { mouse_btn, .. }
                | Event::MouseButtonUp { mouse_btn, .. }
                    if !args.mouse_off =>
                {
                    if let Some(source) = mouse_binding(mouse_btn) {
                        bindings.event(
                            source,
                            matches!(event, Event::MouseButtonDown { .. }),
                            &mut controls,
                            &mut packets,
                            true,
                            true,
                        );
                    }
                    false
                }
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } if args.ballistic_combat_lab && matches!(key.name().as_str(), "4" | "5") => {
                    if controls.focused && !controls.paused {
                        pending_ballistic_rifle = Some(key.name() == "5");
                    }
                    false
                }
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => {
                    bindings.event(&key.name(), true, &mut controls, &mut packets, true, true);
                    false
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    bindings.event(&key.name(), false, &mut controls, &mut packets, true, true);
                    false
                }
                _ => false,
            };
            if reset {
                pending_ballistic_rifle = None;
                bindings.reset();
                sway = native::WeaponMotion::default();
                mouse.set_relative_mouse_mode(
                    &window,
                    controls.focused && !controls.paused && !args.mouse_off,
                );
            }
        }
        state.drain(&mut packets, lab.player().pitch)?;
        if let Some(start) = input_start {
            input_time.push(start.elapsed());
        }
        if !controls.paused && controls.focused && lab.outcome() == Outcome::Running {
            for _ in 0..clock.add(now.duration_since(previous)) {
                bindings.set_context_weapon(
                    Some(lab.combat().weapon().weapon.slot() as u8),
                    &mut controls,
                    &mut packets,
                );
                state.drain(&mut packets, lab.player().pitch)?;
                if let Some(mp5) = pending_ballistic_rifle {
                    if lab.select_ballistic_rifle(mp5) {
                        pending_ballistic_rifle = None;
                    }
                }
                let input = state.next_tick();
                #[cfg(feature = "hitmarker-validation")]
                let input = if let Some(check) = &validation {
                    if check.confirmed {
                        break;
                    }
                    check.input(lab.combat().snapshot().tick)
                } else {
                    input
                };
                let simulation_start = collect_timing.then(Instant::now);
                presentation.step_with_look(
                    &mut lab,
                    input,
                    Instant::now(),
                    controls.look_fraction(),
                );
                if let Some(start) = simulation_start {
                    simulated.push(start.elapsed());
                }
                if args.compiler_combat_lab {
                    use bfsdl::{native_core::Event as CombatEvent, native_world::WorldEvent};
                    for event in presentation.events() {
                        if matches!(
                            event,
                            WorldEvent::Combat(
                                CombatEvent::Damage { .. } | CombatEvent::Killed { .. }
                            ) | WorldEvent::CompilerPhaseTwo { .. }
                                | WorldEvent::PlayerDamaged { .. }
                                | WorldEvent::Victory
                                | WorldEvent::Defeat
                        ) {
                            eprintln!(
                                "compiler_event tick={} {event:?}",
                                lab.combat().snapshot().tick
                            );
                        }
                    }
                }
                if let Some(time) = lab.take_ballistic_sweep_cost() {
                    ballistic_sweeps.push(time);
                }
                if args.ballistic_combat_lab && args.gpu_timing {
                    use bfsdl::native_world::WorldEvent;
                    let tick = lab.combat().snapshot().tick;
                    for event in presentation.events() {
                        if matches!(
                            event,
                            WorldEvent::BallisticDamage { .. }
                                | WorldEvent::BallisticPlayerDamaged { .. }
                                | WorldEvent::Victory
                                | WorldEvent::Defeat
                                | WorldEvent::CompilerPhaseTwo { .. }
                        ) {
                            eprintln!("ballistic_event tick={tick} {event:?}");
                        }
                    }
                    if tick % 30 == 0 {
                        if let Some(actor) = lab.snapshot().actors[0] {
                            eprintln!(
                                "ballistic_actor tick={tick} position={:?} health={:?}",
                                actor.body.center,
                                lab.ballistic_health(actor.id)
                            );
                        }
                    }
                }
                #[cfg(feature = "hitmarker-validation")]
                if let Some(check) = &mut validation {
                    check.confirmed = presentation.events().iter().any(|event| {
                        matches!(
                            event,
                            bfsdl::native_world::WorldEvent::Combat(
                                bfsdl::native_core::Event::Damage { amount: 1.., .. }
                            )
                        )
                    });
                }
                if let Some(effects) = &mut effects {
                    let effects_start = args.gpu_timing.then(Instant::now);
                    effects.tick();
                    for event in presentation.events() {
                        match *event {
                            bfsdl::native_world::WorldEvent::SurfaceImpact(impact) => {
                                effects.emit(impact)
                            }
                            bfsdl::native_world::WorldEvent::DoorOpened { x, y } => {
                                effects.door_opened(x, y)
                            }
                            _ => (),
                        }
                    }
                    if let Some(start) = effects_start {
                        effects_time.push(start.elapsed());
                    }
                }
                if let Some(actors) = &mut actors {
                    actors.observe_events(&lab.snapshot(), presentation.events());
                }
                if lab.outcome() != Outcome::Running {
                    terminal_seen = true;
                    if lab.outcome() == Outcome::Defeat {
                        death_started = Some(now);
                    }
                    mouse.set_relative_mouse_mode(&window, false);
                    break;
                }
            }
        }
        previous = now;
        if pending.as_mut().is_some_and(Pending::ready) {
            pending = None;
            fences_completed += 1;
            if let Some(start) = fence_started.take() {
                fence_time.push(start.elapsed());
            }
        }
        if let Some(skipped) = pacer.poll(now) {
            skipped_frames += skipped;
            deadline_misses += skipped;
            if pending.is_some() {
                gpu_busy_frames += 1;
                skipped_frames += 1;
                continue;
            }
            let start = Instant::now();
            let command = gpu.acquire_command_buffer()?;
            match command.acquire_swapchain_texture(&window) {
                Ok(Some(image)) => {
                    acquired.push(start.elapsed());
                    if (image.width(), image.height()) != (width, height) {
                        Pending::submit(&gpu, command)?.finish()?;
                        return Err("GPU preview drawable changed size".into());
                    }
                    let start = Instant::now();
                    let (origin, eye, direction, pitch, adjusted) = presentation
                        .environment_camera(
                            &lab,
                            now,
                            fov,
                            (state.yaw, state.pitch),
                            controls.look_fraction(),
                        );
                    let (origin, eye, direction, pitch) = if args.environmental_preview.is_some() {
                        ((-7., -4.), 1.65, (0.6, 0.8), 8.)
                    } else {
                        (origin, eye, direction, pitch)
                    };
                    let mut uniforms = gpu_scene::camera_uniform(
                        origin,
                        eye,
                        direction,
                        pitch,
                        adjusted,
                        height as f32 / width as f32,
                        scene.encode,
                    );
                    let (hit, damage, side, _) = presentation.feedback().gpu_pulses();
                    let _ = hit;
                    let grade = identity.visual.grade(
                        lab.health_phase(),
                        lab.combat().snapshot().health,
                        maximum,
                        damage,
                        death_started
                            .map(|stamp| now.saturating_duration_since(stamp).as_secs_f32()),
                        args.reduced_effects,
                    );
                    if args.arsenal_ascension && !args.reduced_effects {
                        uniforms[2][1] = presentation.arsenal_shot_light();
                    }
                    if let Some(effects) = &effects {
                        uniforms[2][2] = f32::from(effects.config.shadow);
                        uniforms[2][3] = f32::from(effects.config.ambient) / 100.;
                    }
                    let draw_arsenal = arsenal.as_mut().filter(|_| {
                        args.arsenal_ascension || lab.combat().weapon().weapon.slot() == 0
                    });
                    let draw_arsenal = if let Some(weapon) = draw_arsenal {
                        if weapon.prepare(
                            &presentation,
                            &lab,
                            sway.sample(now),
                            args.weapon_vibration.unwrap_or(0.40),
                            !args.reduced_effects,
                            (width as usize, height as usize),
                            adjusted,
                            now,
                        )? {
                            if let Some(effects) = &effects {
                                if lab.health_phase().is_some_and(|phase| {
                                    phase == bfsdl::regen_health::Phase::Waiting
                                }) {
                                    weapon.add_splats(
                                        damage,
                                        side,
                                        width,
                                        height,
                                        args.reduced_effects,
                                        identity.visual,
                                    );
                                }
                                weapon.add_feedback(
                                    presentation.feedback(),
                                    (width as usize, height as usize),
                                    args.reduced_effects,
                                );
                                if args.hostility_ascension {
                                    weapon.add_session_hud(
                                        &lab,
                                        (width as usize, height as usize),
                                        controls.paused,
                                    );
                                    if let Some(actors) = &mut actors {
                                        let actors_start = Instant::now();
                                        actors_peak = actors_peak.max(weapon.add_actors(
                                            actors,
                                            &lab,
                                            now,
                                            uniforms,
                                            !args.reduced_effects,
                                            args.combat_identity,
                                            args.enemy_material_study,
                                            args.compiler_visual_study,
                                        ));
                                        if args.compiler_combat_lab {
                                            actors_prepared.push(actors_start.elapsed());
                                            if let Some([rig, skin]) = actors.compiler_costs.take()
                                            {
                                                compiler_rig.push(rig);
                                                compiler_skin.push(skin);
                                            }
                                        }
                                    }
                                }
                                weapon.add_world(effects, uniforms);
                                let flights = lab.ballistic_flights();
                                if !flights.is_empty() {
                                    let tracer_start = args.gpu_timing.then(Instant::now);
                                    weapon.add_ballistic(flights, uniforms);
                                    if let Some(start) = tracer_start {
                                        ballistic_tracers.push(start.elapsed());
                                    }
                                }
                            }
                            if let Err(error) = weapon.upload(&gpu, &command) {
                                Pending::submit(&gpu, command)?.finish()?;
                                return Err(error);
                            }
                            Some(weapon)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if args.combat_vfx {
                        command.push_vertex_uniform_data(
                            0,
                            &[uniforms[0], uniforms[1], uniforms[2], grade],
                        );
                    } else {
                        command.push_vertex_uniform_data(0, &uniforms);
                    }
                    let color = ColorTargetInfo::default()
                        .with_texture(&image)
                        .with_load_op(LoadOp::CLEAR)
                        .with_store_op(StoreOp::STORE)
                        .with_clear_color(sdl3::pixels::Color::RGB(18, 29, 39));
                    let z = DepthStencilTargetInfo::default()
                        .with_texture(&mut depth)
                        .with_clear_depth(1.)
                        .with_load_op(LoadOp::CLEAR)
                        .with_store_op(StoreOp::DONT_CARE)
                        .with_stencil_load_op(LoadOp::DONT_CARE)
                        .with_stencil_store_op(StoreOp::DONT_CARE);
                    let pass = match gpu.begin_render_pass(&command, &[color], Some(&z)) {
                        Ok(pass) => pass,
                        Err(error) => {
                            Pending::submit(&gpu, command)?.finish()?;
                            return Err(error.into());
                        }
                    };
                    if draw_arsenal.is_some() {
                        gpu.set_viewport(
                            &pass,
                            Viewport::new(0., 0., width as f32, height as f32, 0.5, 1.),
                        );
                    }
                    scene.draw(&pass, lab.map());
                    if let Some(weapon) = draw_arsenal {
                        let lens = [
                            1.68 * height as f32 / width as f32,
                            1.68,
                            if scene.encode { 0. } else { 1. },
                            0.,
                        ];
                        if args.combat_vfx {
                            command.push_vertex_uniform_data(0, &[lens, grade]);
                        } else {
                            command.push_vertex_uniform_data(0, &lens);
                        }
                        if args.combat_vfx {
                            weapon.draw(&pass, true);
                        }
                        gpu.set_viewport(
                            &pass,
                            Viewport::new(0., 0., width as f32, height as f32, 0., 0.5),
                        );
                        if !args.enemy_material_study {
                            weapon.draw(&pass, false);
                        }
                    }
                    gpu.end_render_pass(pass);
                    encoded.push(start.elapsed());
                    let start = Instant::now();
                    pending = Some(Pending::submit(&gpu, command)?);
                    fences_submitted += 1;
                    if args.gpu_timing {
                        let completed_submit = Instant::now();
                        fence_started = Some(completed_submit);
                        if let Some(last) = last_submit.replace(completed_submit) {
                            submit_interval.push(completed_submit - last);
                        }
                    }
                    peak_pending = 1;
                    submitted.push(start.elapsed());
                    frames += 1;
                    #[cfg(feature = "hitmarker-validation")]
                    if let Some(check) = &mut validation {
                        if check.confirmed
                            && !check.reported
                            && presentation.feedback().gpu_pulses().0 > 0.
                        {
                            eprintln!(
                                "hitmarker_confirmed slot={} ads={} scale={:.5}",
                                lab.combat().weapon().weapon.slot(),
                                presentation.ads(),
                                arsenal.as_ref().map_or(0., |a| a.marker_scale())
                            );
                            check.reported = true;
                        }
                    }

                    if args.arsenal_ascension {
                        let bit = 1 << lab.combat().weapon().weapon.slot();
                        arsenal_slots |= bit;
                        if !args.reduced_effects && presentation.arsenal_shot_light() > 0.2 {
                            arsenal_lit |= bit;
                        }
                        if presentation.ads() > 0.8 {
                            arsenal_ads |= bit;
                        }
                    }
                }
                Ok(None) => {
                    swapchain_misses += 1;
                    submission::cancel(command)?;
                    skipped_frames += 1;
                }
                Err(error) => {
                    submission::cancel(command)?;
                    return Err(error.into());
                }
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    let start = Instant::now();
    if let Some(mut fence) = pending.take() {
        fence.finish()?;
        fences_completed += 1;
    }
    eprintln!(
        "gpu_shutdown_wait_cpu_us={} gpu_pending_peak={peak_pending} gpu_pending_final=0 gpu_busy_frames={gpu_busy_frames} gpu_elapsed_seconds={:.3}",
        start.elapsed().as_micros(),
        started.elapsed().as_secs_f64()
    );
    mouse.set_relative_mouse_mode(&window, false);
    if let Some(initialization) = initialization {
        eprintln!("gpu_initialization_us={} gpu_requested_slots={} gpu_deadline_misses={deadline_misses} gpu_swapchain_empty={swapchain_misses} gpu_fences_submitted={fences_submitted} gpu_fences_completed={fences_completed}",
            (started - initialization).as_micros(), frames + skipped_frames);
        input_time.report("gpu_input_poll_cpu");
        effects_time.report("gpu_effects_tick_cpu");
        fence_time.report("gpu_fence_observed_cpu_wall");
        submit_interval.report("gpu_submit_interval_wall");
    }
    if args.compiler_combat_lab {
        simulated.report("compiler_simulation_and_events_cpu");
        actors_prepared.report("compiler_rig_skin_and_geometry_cpu");
        compiler_rig.report("compiler_skeletal_evaluation_cpu");
        compiler_skin.report("compiler_skin_and_geometry_cpu");
    } else if args.gpu_timing {
        simulated.report("gpu_simulation_and_events_cpu");
    }
    acquired.report("gpu_acquire_cpu");
    encoded.report("gpu_render_encode_cpu");
    submitted.report("gpu_submit_present_cpu");
    eprintln!(
        "gpu_frames={frames} missed={skipped_frames} dropped_ticks={} GPU timestamps unavailable",
        prior_dropped_ticks.saturating_add(clock.dropped())
    );
    if args.hostility_ascension {
        eprintln!(
            "gpu_hostility_actors_peak={actors_peak} gpu_hostility_terminal={terminal_seen} gpu_hostility_restarts={restarts}"
        );
    }
    if let Some(effects) = &effects {
        eprintln!(
            "gpu_vfx_contacts={} gpu_vfx_particles_peak={} gpu_vfx_marks_peak={}",
            effects.contacts, effects.peak_particles, effects.peak_marks
        );
    }
    if args.arsenal_ascension {
        eprintln!(
            "gpu_arsenal_slots={arsenal_slots:x} gpu_arsenal_ads={arsenal_ads:x} gpu_arsenal_lit={arsenal_lit:x}"
        );
    }
    ballistic_sweeps.report("ballistic_sweep_and_impact_cpu");
    ballistic_tracers.report("ballistic_tracer_geometry_cpu");
    if let Some((shots, hits, reserve)) = lab.ballistic_metrics() {
        eprintln!(
            "ballistic_shots={shots} ballistic_hits={hits} ballistic_rifle_reserve={reserve}"
        );
    }
    if frames == 0 {
        return Err("GPU preview submitted no frames".into());
    }
    Ok(())
}

#[cfg(feature = "hitmarker-validation")]
mod hitmarker_validation {
    use bfsdl::{
        native_core::Weapon,
        native_world::{Lab, TickInput},
    };
    pub(super) struct Session {
        weapon: Weapon,
        ads: bool,
        pub confirmed: bool,
        pub reported: bool,
    }
    impl Session {
        pub(super) fn load(lab: &mut Lab) -> super::Result<Option<Self>> {
            let Some(value) = std::env::var_os("AW_HITMARKER_WEAPON") else {
                return Ok(None);
            };
            let weapon = match value.to_str() {
                Some("umbral") => Weapon::Pistol,
                Some("sima") => Weapon::Shotgun,
                Some("linde") => Weapon::Knife,
                Some("estrato") => Weapon::Rifle,
                _ => return Err("Arma desconocida en la validación del hitmarker".into()),
            };
            lab.arrange_hitmarker_validation();
            Ok(Some(Self {
                weapon,
                ads: std::env::var_os("AW_HITMARKER_ADS").is_some(),
                confirmed: false,
                reported: false,
            }))
        }
        pub(super) fn input(&self, tick: u64) -> TickInput {
            let mut input = TickInput::default();
            input.player.ads = self.ads;
            input.player.crouch = true;
            input.combat.select = (tick == 0).then_some(self.weapon);
            input.combat.fire = tick >= 18 && tick % 20 < 19;
            input
        }
    }
}
