//! Experimental pistol and baked hands on the GPU environment pass.
use super::{submission::Pending, Result};
use bfsdl::GpuViewmodel;
use sdl3::{gpu::*, video::Window};

// Fixed-length ASCII HUD formatting avoids per-frame heap allocation.
struct Line {
    bytes: [u8; 96],
    len: usize,
}
impl Default for Line {
    fn default() -> Self {
        Self {
            bytes: [0; 96],
            len: 0,
        }
    }
}
impl Line {
    fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or_default()
    }
}
impl std::fmt::Write for Line {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len + text.len();
        let Some(buffer) = self.bytes.get_mut(self.len..end) else {
            return Err(std::fmt::Error);
        };
        buffer.copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}

pub(super) struct Arsenal {
    mesh: GpuViewmodel,
    ascension: bool,
    world_start: usize,
    vertices: Buffer,
    transfer: TransferBuffer,
    skin: Texture<'static>,
    sampler: Sampler,
    pipeline: GraphicsPipeline,
    reticle: bfsdl::native::ReticleMotion,
    reticle_slot: Option<usize>,
    hitmarker_scale: f32,
    combat_vfx: bool,
    enemy_atlas: Option<(Texture<'static>, Sampler)>,
}

impl Arsenal {
    pub(super) fn new(
        gpu: &Device,
        window: &Window,
        ascension: bool,
        combat_vfx: bool,
        enemy_materials: bool,
        experimental_mp5: bool,
    ) -> Result<Self> {
        let vertex_shader: &[u8] = if combat_vfx {
            include_bytes!("../assets/gpu/combat_arsenal.vert.dxbc")
        } else if ascension {
            include_bytes!("../assets/gpu/full_arsenal.vert.dxbc")
        } else {
            include_bytes!("../assets/gpu/arsenal.vert.dxbc")
        };
        let fragment_shader: &[u8] = if combat_vfx {
            include_bytes!("../assets/gpu/combat_arsenal.frag.dxbc")
        } else if ascension {
            include_bytes!("../assets/gpu/full_arsenal.frag.dxbc")
        } else {
            include_bytes!("../assets/gpu/arsenal.frag.dxbc")
        };
        let mut attributes = vec![
            VertexAttribute::new()
                .with_location(0)
                .with_format(VertexElementFormat::Float3),
            VertexAttribute::new()
                .with_location(1)
                .with_offset(12)
                .with_format(VertexElementFormat::Float2),
            VertexAttribute::new()
                .with_location(2)
                .with_offset(20)
                .with_format(VertexElementFormat::Float4),
        ];
        if ascension {
            attributes.push(
                VertexAttribute::new()
                    .with_location(3)
                    .with_offset(36)
                    .with_format(VertexElementFormat::Float3),
            );
        }
        let vs = gpu
            .create_shader()
            .with_code(ShaderFormat::DXBC, vertex_shader, ShaderStage::Vertex)
            .with_entrypoint(c"VSMain")
            .with_uniform_buffers(1)
            .build()?;
        let ps = gpu
            .create_shader()
            .with_code(ShaderFormat::DXBC, fragment_shader, ShaderStage::Fragment)
            .with_entrypoint(c"PSMain")
            .with_samplers(if combat_vfx { 2 } else { 1 })
            .build()?;
        let blend = ColorTargetBlendState::new()
            .with_enable_blend(combat_vfx)
            .with_src_color_blendfactor(BlendFactor::SrcAlpha)
            .with_dst_color_blendfactor(BlendFactor::OneMinusSrcAlpha)
            .with_color_blend_op(BlendOp::Add)
            .with_src_alpha_blendfactor(BlendFactor::One)
            .with_dst_alpha_blendfactor(BlendFactor::Zero)
            .with_alpha_blend_op(BlendOp::Add);
        let pipeline = gpu
            .create_graphics_pipeline()
            .with_vertex_shader(&vs)
            .with_fragment_shader(&ps)
            .with_primitive_type(PrimitiveType::TriangleList)
            .with_vertex_input_state(
                VertexInputState::new()
                    .with_vertex_buffer_descriptions(&[VertexBufferDescription::new()
                        .with_slot(0)
                        .with_pitch(48)
                        .with_input_rate(VertexInputRate::Vertex)])
                    .with_vertex_attributes(&attributes),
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
                    .with_color_target_descriptions(&[ColorTargetDescription::new()
                        .with_format(gpu.get_swapchain_texture_format(window))
                        .with_blend_state(blend)])
                    .with_has_depth_stencil_target(true)
                    .with_depth_stencil_format(TextureFormat::D16Unorm),
            )
            .build()?;
        let layers = if ascension { 9 } else { 1 };
        let skin = gpu.create_texture(
            TextureCreateInfo::new()
                .with_type(if ascension {
                    TextureType::_2DArray
                } else {
                    TextureType::_2D
                })
                .with_width(512)
                .with_height(512)
                .with_layer_count_or_depth(layers)
                .with_num_levels(1)
                .with_format(TextureFormat::R8g8b8a8Unorm)
                .with_usage(TextureUsage::SAMPLER),
        )?;
        let sampler = gpu.create_sampler(
            SamplerCreateInfo::new()
                .with_min_filter(Filter::Nearest)
                .with_mag_filter(Filter::Nearest)
                .with_address_mode_u(SamplerAddressMode::ClampToEdge)
                .with_address_mode_v(SamplerAddressMode::ClampToEdge),
        )?;

        let staging = gpu
            .create_transfer_buffer()
            .with_size(512 * 512 * 4 * layers)
            .with_usage(TransferBufferUsage::UPLOAD)
            .build()?;
        let mut mapped = staging.map::<[u8; 4]>(gpu, false);
        for (out, rgb) in mapped
            .mem_mut()
            .iter_mut()
            .zip(GpuViewmodel::skin_rgb().chunks_exact(3))
        {
            *out = [rgb[0], rgb[1], rgb[2], 255];
        }
        if ascension {
            let pixels = include_bytes!("../assets/gpu/full-arsenal-atlas.rgba");
            for (out, rgba) in mapped.mem_mut()[512 * 512..]
                .iter_mut()
                .zip(pixels.chunks_exact(4))
            {
                *out = [rgba[0], rgba[1], rgba[2], rgba[3]];
            }
        }
        mapped.unmap();
        let command = gpu.acquire_command_buffer()?;
        let pass = match gpu.begin_copy_pass(&command) {
            Ok(pass) => pass,
            Err(error) => {
                super::submission::cancel(command)?;
                return Err(error.into());
            }
        };
        for layer in 0..layers {
            pass.upload_to_gpu_texture(
                TextureTransferInfo::new()
                    .with_transfer_buffer(&staging)
                    .with_offset(layer * 512 * 512 * 4),
                TextureRegion::new()
                    .with_texture(&skin)
                    .with_width(512)
                    .with_height(512)
                    .with_depth(1)
                    .with_layer(layer),
                false,
            );
        }
        gpu.end_copy_pass(pass);
        Pending::submit(gpu, command)?.finish()?;

        let mut mesh = GpuViewmodel::default();
        let capacity = if ascension {
            mesh.reserve_for_ascension()?
        } else {
            GpuViewmodel::capacity()
        };
        let capacity = capacity
            + if combat_vfx { 24576 } else { 0 }
            + if experimental_mp5 {
                GpuViewmodel::mp5_vertex_count()?
            } else {
                0
            };
        let bytes = (capacity * 48) as u32;
        let vertices = gpu
            .create_buffer()
            .with_size(bytes)
            .with_usage(BufferUsageFlags::VERTEX)
            .build()?;
        let transfer = gpu
            .create_transfer_buffer()
            .with_size(bytes)
            .with_usage(TransferBufferUsage::UPLOAD)
            .build()?;
        mesh.vertices.reserve_exact(capacity);
        Ok(Self {
            mesh,
            ascension,
            world_start: 0,
            vertices,
            transfer,
            skin,
            sampler,
            pipeline,
            reticle: Default::default(),
            reticle_slot: None,
            hitmarker_scale: 0.,
            combat_vfx,
            enemy_atlas: enemy_materials
                .then(|| upload_enemy_atlas(gpu))
                .transpose()?,
        })
    }

    pub(super) fn prepare(
        &mut self,
        presentation: &bfsdl::native_presentation::Presentation,
        lab: &bfsdl::native_world::Lab,
        sway: (f64, f64),
        vibration: f64,
        effects: bool,
        size: (usize, usize),
        fov: f64,
        now: std::time::Instant,
    ) -> Result<bool> {
        let Some(mut pose) =
            presentation.gpu_pistol_pose(lab, sway, vibration, effects, self.ascension)
        else {
            return Ok(false);
        };
        if let Some(ticks) = lab.mp5_reload_ticks() {
            pose.reload = ((u16::from(pose.reload) * 54) / ticks).min(54) as u8;
        }
        if self.ascension {
            let player = lab.player();
            let moving = player.velocity.x != 0 || player.velocity.y != 0;
            self.mesh.prepare_ascension_with_mp5(
                pose,
                lab.combat().snapshot().tick,
                moving,
                player.height,
                player.slide,
                if effects {
                    presentation.arsenal_contact_light()
                } else {
                    0.
                },
                if effects {
                    presentation.arsenal_flash(lab.combat().weapon().weapon, false)
                } else {
                    0.
                },
                presentation.arsenal_flash(lab.combat().weapon().weapon, !effects),
                lab.ballistic_mp5(),
            )?;
            let state = lab.snapshot();
            let slot = lab.combat().weapon().weapon.slot();
            if self.reticle_slot != Some(slot) {
                self.reticle = Default::default();
                self.reticle_slot = Some(slot);
            }
            let radius = self.reticle.observe(state.spread, now);
            let opacity = presentation.reticle_opacity() as f32;
            let lens = bfsdl::native::Lens::new(size, 1, fov)?;
            let visible = opacity > 0. && lab.outcome() == bfsdl::native_world::Outcome::Running;
            let mp5 = lab.ballistic_mp5() && slot == 3;
            let mut extent = (0_isize, 0_isize);
            bfsdl::native::lab_reticle_pixels(lens, slot as u8, radius, mp5, |x, y| {
                extent.0 = extent.0.max(x.abs());
                extent.1 = extent.1.max(y.abs());
            });
            self.hitmarker_scale = hitmarker_scale(size.0, slot, visible, extent);
            #[cfg(feature = "hitmarker-validation")]
            let regression = std::env::var("AW_HITMARKER_VARIANT").as_deref() == Ok("regresion");
            #[cfg(not(feature = "hitmarker-validation"))]
            let regression = false;
            let hit = presentation.feedback().gpu_pulses().0;
            if visible || (regression && hit > 0.) {
                let pixels = &mut self.mesh.vertices;
                let mut quad = |x: isize, y: isize, z: f32, rgb: [f32; 3]| {
                    let unit = 2. * z / (1.68 * size.1 as f32);
                    for (u, v) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                        pixels.push([
                            (x + u) as f32 * unit,
                            (y + v) as f32 * unit,
                            z,
                            if visible { opacity } else { hit },
                            0.,
                            rgb[0],
                            rgb[1],
                            rgb[2],
                            4.5,
                            0.,
                            0.,
                            0.,
                        ]);
                    }
                };
                let strength = if regression {
                    hit * if effects { 1. } else { 0.65 }
                } else {
                    0.
                };
                let ink = [
                    223. + 32. * strength,
                    246. - 67. * strength,
                    245. - 168. * strength,
                ]
                .map(|v| v / 255.);
                if visible {
                    bfsdl::native::lab_reticle_pixels(lens, slot as u8, radius, mp5, |x, y| {
                        if opacity == 1. {
                            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                                quad(x + dx, y + dy, 0.159, [18. / 255., 23. / 255., 31. / 255.]);
                            }
                        }
                        quad(x, y, 0.155, ink);
                    });
                } else {
                    quad(0, 0, 0.155, ink);
                }
            }
        } else {
            self.mesh.prepare(pose);
        }
        self.world_start = self.mesh.vertices.len();
        Ok(true)
    }

    #[cfg(feature = "hitmarker-validation")]
    pub(super) fn marker_scale(&self) -> f32 {
        self.hitmarker_scale
    }

    pub(super) fn add_feedback(
        &mut self,
        feedback: &bfsdl::combat_feedback::Feedback,
        size: (usize, usize),
        reduced: bool,
    ) {
        let (hit, damage, side, critical) = feedback.gpu_pulses();
        let (w, h) = (size.0 as f32, size.1 as f32);
        let mut rect =
            |x: f32, y: f32, width: f32, height: f32, rgb: [f32; 3], alpha: f32, material: f32| {
                if alpha <= 0. {
                    return;
                }
                let z = 0.151;
                let unit = 2. * z / (1.68 * h);
                for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)] {
                    self.mesh.vertices.push([
                        (x + u * width - w / 2.) * unit,
                        (y + v * height - h / 2.) * unit,
                        z,
                        alpha,
                        0.,
                        rgb[0],
                        rgb[1],
                        rgb[2],
                        material,
                        0.,
                        0.,
                        0.,
                    ]);
                }
            };
        let ink = [0.92, 0.16, 0.19];
        let band = if reduced { 2. } else { (h / 36.).max(3.) };
        let opacity = damage * if reduced { 0.30 } else { 0.62 };
        for y in [0., h - band] {
            rect(0., y, w, band, ink, opacity, 4.5);
        }
        for x in [0., w - band] {
            rect(x, band, band, h - 2. * band, ink, opacity, 4.5);
        }
        match side {
            1 => rect(w / 2. - 5., band + 5., 11., 3., ink, damage, 4.5),
            2 => rect(w - band - 9., h / 2. - 5., 3., 11., ink, damage, 4.5),
            3 => rect(w / 2. - 5., h - band - 8., 11., 3., ink, damage, 4.5),
            4 => rect(band + 5., h / 2. - 5., 3., 11., ink, damage, 4.5),
            _ => (),
        }
        if critical {
            rect(0., h - 2., w, 2., ink, 0.88, 4.5);
        }
        #[cfg(feature = "hitmarker-validation")]
        match std::env::var("AW_HITMARKER_VARIANT").as_deref() {
            Ok("original") => {
                for gap in 4..9 {
                    let offset = gap as f32 * w / 320.;
                    for (x, y) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                        rect(
                            w / 2. + x * offset,
                            h / 2. + y * offset,
                            2.,
                            2.,
                            [0.94; 3],
                            hit * 0.85,
                            4.5,
                        );
                    }
                }
                self.world_start = self.mesh.vertices.len();
                return;
            }
            Ok("regresion") => {
                self.world_start = self.mesh.vertices.len();
                return;
            }
            _ => (),
        }
        if hit > 0. {
            let scale = self.hitmarker_scale;
            if scale > 0. {
                // Enlarge only the raster sample to a whole pixel when a scaled
                // segment would otherwise disappear between two pixel centers.
                let side = (2. * scale).max(1.);
                for gap in 4..9 {
                    let offset = (gap as f32 * (w / 320.) * scale).max(1.);
                    let origin = (offset - 0.5 * side).floor().max(0.) + 1.;
                    for (x, y) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                        let at = |center, sign| {
                            if sign > 0. {
                                center + origin
                            } else {
                                center + 1. - origin - side
                            }
                        };
                        rect(
                            at(w / 2., x),
                            at(h / 2., y),
                            side,
                            side,
                            [0.94; 3],
                            hit * 0.85,
                            4.55,
                        );
                    }
                }
            }
        }
        self.world_start = self.mesh.vertices.len();
    }

    pub(super) fn add_splats(
        &mut self,
        damage: f32,
        side: u8,
        width: u32,
        height: u32,
        reduced: bool,
        visual: bfsdl::identity_config::Visual,
    ) {
        if damage <= 0. {
            return;
        }
        let life = (damage * 1.8).min(1.);
        let power = life
            * if reduced {
                visual.splat_reduced
            } else {
                visual.splat_opacity
            };
        let left = if side == 2 { 1. } else { -1. };
        let z = 0.154;
        for (x, y, size) in [
            (left * 0.79, -0.48, 0.19),
            (-left * 0.9, 0.55, 0.15),
            (left * 0.66, 0.84, 0.12),
        ] {
            let scale = size * (1. - 0.36 * life);
            for (u, v) in [
                (-1., -1.),
                (1., -1.),
                (1., 1.),
                (-1., -1.),
                (1., 1.),
                (-1., 1.),
            ] {
                self.mesh.vertices.push([
                    (x + u * scale) * z / (1.68 * height as f32 / width as f32),
                    (y + v * scale) * z / 1.68,
                    z,
                    u,
                    v,
                    0.48,
                    0.018,
                    0.025,
                    4.65,
                    power,
                    0.,
                    0.,
                ]);
            }
        }
    }

    pub(super) fn add_session_hud(
        &mut self,
        lab: &bfsdl::native_world::Lab,
        size: (usize, usize),
        paused: bool,
    ) {
        use bfsdl::native_world::Outcome;
        use font8x8::{UnicodeFonts, BASIC_FONTS};
        use std::fmt::Write;
        let (w, h) = (size.0 as f32, size.1 as f32);
        let text_size = (w / 480.).floor().max(1.);
        let mut rect = |x: f32, y: f32, width: f32, height: f32, z: f32, c: [f32; 3]| {
            let unit = 2. * z / (1.68 * h);
            for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 0.), (1., 1.), (0., 1.)] {
                self.mesh.vertices.push([
                    (x + u * width - w / 2.) * unit,
                    (y + v * height - h / 2.) * unit,
                    z,
                    1.,
                    0.,
                    c[0],
                    c[1],
                    c[2],
                    4.5,
                    0.,
                    0.,
                    0.,
                ]);
            }
        };
        let mut text = |x: f32, y: f32, text: &str| {
            let background = [0.065, 0.095, 0.13];
            rect(
                x - 4.,
                y - 3.,
                text.chars().count() as f32 * 8. * text_size + 8.,
                8. * text_size + 6.,
                0.1508,
                background,
            );
            for (index, ch) in text.chars().enumerate() {
                if let Some(rows) = BASIC_FONTS.get(ch) {
                    for (line, bits) in rows.into_iter().enumerate() {
                        let mut column = 0;
                        while column < 8 {
                            if bits & (1 << column) == 0 {
                                column += 1;
                                continue;
                            }
                            let start = column;
                            while column < 8 && bits & (1 << column) != 0 {
                                column += 1;
                            }
                            rect(
                                x + (index * 8 + start) as f32 * text_size,
                                y + line as f32 * text_size,
                                (column - start) as f32 * text_size,
                                text_size,
                                0.1503,
                                [0.82, 0.96, 0.91],
                            );
                        }
                    }
                }
            }
        };
        let state = lab.snapshot();
        let mut hud = Line::default();
        let _ = write!(
            hud,
            "SALUD {}   CARGADOR {}   RESERVA {}   OBJETIVOS {}",
            state.combat.health,
            state.weapon.magazine,
            if state.weapon.weapon == bfsdl::native_core::Weapon::Rifle {
                lab.ballistic_metrics()
                    .map_or(u16::from(state.weapon.reserve), |(_, _, reserve)| reserve)
            } else {
                u16::from(state.weapon.reserve)
            },
            state
                .actors
                .iter()
                .flatten()
                .filter(|a| a.health > 0)
                .count()
        );
        text(10., h - 12. - text_size * 8., hud.text());
        if let Some(health) = lab.ballistic_health(bfsdl::native_core::EntityId(0)) {
            let mut detail = Line::default();
            let name = if lab.ballistic_mp5()
                && state.weapon.weapon == bfsdl::native_core::Weapon::Rifle
            {
                "MP5 PROTOTIPO"
            } else {
                "BALISTICA"
            };
            let _ = write!(
                detail,
                "{}   OBJ 1 {}.{:02} HP",
                name,
                health / 100,
                health % 100
            );
            text(10., h - 12. - text_size * 18., detail.text());
        }
        if state.outcome != Outcome::Running || paused {
            let title = match state.outcome {
                Outcome::Victory => "VICTORIA",
                Outcome::Defeat => "DERROTA",
                _ => "PAUSA",
            };
            text(
                w / 2. - (title.len() as f32 * 4. * text_size),
                h * 0.35,
                title,
            );
            let stats = lab.stats();
            let mut summary = Line::default();
            let _ = write!(
                summary,
                "DISPAROS {}  BAJAS {}  TURNOS {}",
                stats.shots, stats.kills, stats.turns
            );
            text(
                w / 2. - (summary.text().len() as f32 * 4. * text_size),
                h * 0.42,
                summary.text(),
            );
            let guide = if paused {
                "ESC CONTINUAR   R REINICIAR   X SALIR"
            } else {
                "R REINICIAR   X SALIR"
            };
            text(
                w / 2. - (guide.len() as f32 * 4. * text_size),
                h * 0.49,
                guide,
            );
        }
        self.world_start = self.mesh.vertices.len();
    }

    pub(super) fn add_actors(
        &mut self,
        actors: &mut bfsdl::native::hostility::GpuActors,
        lab: &bfsdl::native_world::Lab,
        now: std::time::Instant,
        camera: [[f32; 4]; 3],
        effects: bool,
        production: bool,
        study: bool,
        compiler_only: bool,
    ) -> usize {
        let [origin, heading, settings] = camera;
        let textured = self.enemy_atlas.is_some();
        let mut emit = |triangle: [[f32; 3]; 3], color: [f32; 3], uv: Option<[[f32; 2]; 3]>| {
            for (index, point) in triangle.into_iter().enumerate() {
                let x = point[0] - origin[0];
                let y = point[1] - origin[1];
                let depth = x * heading[0] + y * heading[1];
                let right = -x * heading[1] + y * heading[0];
                let elevation = point[2] - origin[2];
                let position = [
                    right * heading[2],
                    (elevation - origin[3] * depth) * heading[3],
                    depth,
                ];
                let vertex = if let Some(uv) = uv {
                    [
                        position[0],
                        position[1],
                        position[2],
                        uv[index][0],
                        uv[index][1],
                        settings[3],
                        settings[1],
                        0.,
                        3.625,
                        right,
                        elevation,
                        depth,
                    ]
                } else {
                    [
                        position[0],
                        position[1],
                        position[2],
                        0.,
                        0.,
                        color[0],
                        color[1],
                        color[2],
                        3.6,
                        0.,
                        0.,
                        0.,
                    ]
                };
                self.mesh.vertices.push(vertex);
            }
        };
        if study {
            bfsdl::native::hostility::GpuActors::material_study(
                [origin[0], origin[1], origin[2]],
                [heading[0], heading[1]],
                textured,
                lab.combat().snapshot().tick,
                compiler_only,
                actors.config,
                &mut emit,
            )
        } else {
            actors.triangles(
                &lab.snapshot(),
                now,
                effects,
                production,
                textured,
                &mut emit,
            )
        }
    }

    pub(super) fn add_ballistic(
        &mut self,
        flights: &[bfsdl::ballistics::Flight],
        [origin, heading, _]: [[f32; 4]; 3],
    ) {
        for flight in flights {
            if flight.previous == flight.position {
                continue;
            }
            let project = |point: [i32; 3]| {
                let [x, y, z] = point.map(|v| v as f32 / 256.);
                let x = x - origin[0];
                let y = y - origin[1];
                let depth = x * heading[0] + y * heading[1];
                [
                    (-x * heading[1] + y * heading[0]) * heading[2],
                    (z - origin[2] - origin[3] * depth) * heading[3],
                    depth,
                ]
            };
            let ends = [project(flight.previous), project(flight.position)];
            if ends.iter().any(|p| p[2] <= 0.14) {
                continue;
            }
            for (index, side) in [(0, -1.), (1, -1.), (1, 1.), (0, -1.), (1, 1.), (0, 1.)] {
                let [x, y, depth] = ends[index];
                self.mesh.vertices.push([
                    x + side * 0.012,
                    y + side * 0.012,
                    depth,
                    side * 0.50,
                    (index as f32 - 0.5) * 1.20,
                    1.,
                    0.67,
                    0.28,
                    3.75,
                    0.86,
                    0.,
                    0.,
                ]);
            }
        }
    }

    pub(super) fn add_world(
        &mut self,
        effects: &bfsdl::combat_vfx::Effects,
        camera: [[f32; 4]; 3],
    ) {
        let [origin, heading, _] = camera;
        for element in effects.elements() {
            let z = |p: [f32; 3]| (p[0] - origin[0]) * heading[0] + (p[1] - origin[1]) * heading[1];
            if z(element.position) <= 0.14 + element.size {
                continue;
            }
            for [u, v] in [
                [-1., -1.],
                [1., -1.],
                [1., 1.],
                [-1., -1.],
                [1., 1.],
                [-1., 1.],
            ] {
                let mut p = element.position;
                let du = u * element.size;
                let dv = v * element.size;
                match element.axis {
                    0 => {
                        p[1] += du;
                        p[2] += dv;
                    }
                    1 => {
                        p[0] += du;
                        p[2] += dv;
                    }
                    2 => {
                        p[0] += du;
                        p[1] += dv;
                    }
                    _ => {
                        p[0] -= du * heading[1];
                        p[1] += du * heading[0];
                        p[2] += dv;
                    }
                }
                let depth = z(p);
                let right = -(p[0] - origin[0]) * heading[1] + (p[1] - origin[1]) * heading[0];
                self.mesh.vertices.push([
                    right * heading[2],
                    (p[2] - origin[2] - origin[3] * depth) * heading[3],
                    depth,
                    u,
                    v,
                    element.color[0],
                    element.color[1],
                    element.color[2],
                    3.75,
                    element.alpha,
                    0.,
                    0.,
                ]);
            }
        }
    }

    pub(super) fn upload(&self, gpu: &Device, command: &CommandBuffer) -> Result<()> {
        // The environment loop has already retired its previous submission.
        let mut mapped = self.transfer.map::<[f32; 12]>(gpu, false);
        mapped.mem_mut()[..self.mesh.vertices.len()].copy_from_slice(&self.mesh.vertices);
        mapped.unmap();
        let pass = gpu.begin_copy_pass(command)?;
        pass.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&self.transfer),
            BufferRegion::new()
                .with_buffer(&self.vertices)
                .with_size((self.mesh.vertices.len() * 48) as u32),
            false,
        );
        gpu.end_copy_pass(pass);
        Ok(())
    }

    pub(super) fn draw(&self, pass: &RenderPass, world: bool) {
        let (start, end) = if world {
            (self.world_start, self.mesh.vertices.len())
        } else {
            (0, self.world_start)
        };
        if start == end {
            return;
        }
        pass.bind_graphics_pipeline(&self.pipeline);
        pass.bind_vertex_buffers(0, &[BufferBinding::new().with_buffer(&self.vertices)]);
        let skin = TextureSamplerBinding::new()
            .with_texture(&self.skin)
            .with_sampler(&self.sampler);
        if self.combat_vfx {
            let material = self.enemy_atlas.as_ref().map_or_else(
                || {
                    TextureSamplerBinding::new()
                        .with_texture(&self.skin)
                        .with_sampler(&self.sampler)
                },
                |(texture, sampler)| {
                    TextureSamplerBinding::new()
                        .with_texture(texture)
                        .with_sampler(sampler)
                },
            );
            pass.bind_fragment_samplers(0, &[skin, material]);
        } else {
            pass.bind_fragment_samplers(0, &[skin]);
        }
        pass.draw_primitives(end - start, 1, start, 0);
    }
}

fn upload_enemy_atlas(gpu: &Device) -> Result<(Texture<'static>, Sampler)> {
    use bfsdl::native::hostility::{validate_enemy_materials, ENEMY_ATLAS, ENEMY_MIPS};
    validate_enemy_materials()?;
    let atlas = gpu.create_texture(
        TextureCreateInfo::new()
            .with_type(TextureType::_2DArray)
            .with_width(512)
            .with_height(512)
            .with_layer_count_or_depth(2)
            .with_num_levels(ENEMY_MIPS.len() as u32)
            .with_format(TextureFormat::R8g8b8a8Unorm)
            .with_usage(TextureUsage::SAMPLER),
    )?;
    let sampler = gpu.create_sampler(
        SamplerCreateInfo::new()
            .with_min_filter(Filter::Linear)
            .with_mag_filter(Filter::Nearest)
            .with_mipmap_mode(SamplerMipmapMode::Linear)
            .with_max_lod((ENEMY_MIPS.len() - 1) as f32)
            .with_address_mode_u(SamplerAddressMode::ClampToEdge)
            .with_address_mode_v(SamplerAddressMode::ClampToEdge),
    )?;
    let staging = gpu
        .create_transfer_buffer()
        .with_size(ENEMY_ATLAS.len() as u32)
        .with_usage(TransferBufferUsage::UPLOAD)
        .build()?;
    let mut mapped = staging.map::<u8>(gpu, false);
    mapped.mem_mut().copy_from_slice(ENEMY_ATLAS);
    mapped.unmap();
    let command = gpu.acquire_command_buffer()?;
    let pass = match gpu.begin_copy_pass(&command) {
        Ok(pass) => pass,
        Err(error) => {
            super::submission::cancel(command)?;
            return Err(error.into());
        }
    };
    let mut offset = 0;
    for layer in 0..2 {
        for (mip, edge) in ENEMY_MIPS.into_iter().enumerate() {
            pass.upload_to_gpu_texture(
                TextureTransferInfo::new()
                    .with_transfer_buffer(&staging)
                    .with_offset(offset),
                TextureRegion::new()
                    .with_texture(&atlas)
                    .with_width(edge)
                    .with_height(edge)
                    .with_depth(1)
                    .with_layer(layer)
                    .with_mip_level(mip as u32),
                false,
            );
            offset += 4 * edge * edge;
        }
    }
    gpu.end_copy_pass(pass);
    Pending::submit(gpu, command)?.finish()?;
    eprintln!(
        "ms01_enemy_atlas_bytes={} layers=2 mips={}",
        ENEMY_ATLAS.len(),
        ENEMY_MIPS.len()
    );
    Ok((atlas, sampler))
}

fn hitmarker_scale(width: usize, slot: usize, visible: bool, extent: (isize, isize)) -> f32 {
    let unit = width as f32 / 320.;
    let desired: f32 = [0.50, 0.65, 0.22, 0.55][slot];
    // Linde occupies one foreground pixel. The historical dark outline
    // supplies the 3x3 footprint for its four independent diagonal samples.
    let cap = if slot == 2 {
        1.
    } else if visible {
        extent.0.min(extent.1).max(1) as f32
    } else {
        (unit * 2.).floor().max(2.)
    };
    desired.min(cap / (8. * unit + 2.))
}

#[cfg(test)]
mod hitmarker_tests {
    use super::*;
    #[test]
    fn hitmarker_scales_to_the_available_reticle() {
        for w in [320, 960, 1280] {
            let unit = w as f32 / 320.;
            for slot in 0..4 {
                for (x, y) in [(3, 3), (30, 12), (60, 48)] {
                    let scale = hitmarker_scale(w, slot, true, (x, y));
                    let cap = if slot == 2 { 1. } else { x.min(y) as f32 };
                    let side = (2. * scale).max(1.);
                    let offset = (8. * unit * scale).max(1.);
                    let end = (offset - 0.5 * side).floor().max(0.) + side;
                    assert!(end <= cap);
                    assert!(scale > 0. && scale < 1.);
                }
                assert!(hitmarker_scale(w, slot, false, (0, 0)) > 0.);
            }
        }
    }
}
