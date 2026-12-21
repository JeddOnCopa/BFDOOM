//! Experimental pistol and baked hands on the GPU environment pass.
use super::{submission::Pending, Result};
use bfsdl::GpuViewmodel;
use sdl3::{gpu::*, video::Window};

pub(super) struct Arsenal {
    mesh: GpuViewmodel,
    ascension: bool,
    vertices: Buffer,
    transfer: TransferBuffer,
    skin: Texture<'static>,
    sampler: Sampler,
    pipeline: GraphicsPipeline,
}

impl Arsenal {
    pub(super) fn new(gpu: &Device, window: &Window, ascension: bool) -> Result<Self> {
        let vertex_shader: &[u8] = if ascension {
            include_bytes!("../assets/gpu/full_arsenal.vert.dxbc")
        } else {
            include_bytes!("../assets/gpu/arsenal.vert.dxbc")
        };
        let fragment_shader: &[u8] = if ascension {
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
                        .with_format(gpu.get_swapchain_texture_format(window))])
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
            vertices,
            transfer,
            skin,
            sampler,
            pipeline,
        })
    }

    pub(super) fn prepare(
        &mut self,
        presentation: &bfsdl::native_presentation::Presentation,
        lab: &bfsdl::native_world::Lab,
        sway: (f64, f64),
        vibration: f64,
        effects: bool,
    ) -> Result<bool> {
        let Some(pose) =
            presentation.gpu_pistol_pose(lab, sway, vibration, effects, self.ascension)
        else {
            return Ok(false);
        };
        if self.ascension {
            let player = lab.player();
            let moving = player.velocity.x != 0 || player.velocity.y != 0;
            self.mesh.prepare_ascension(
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
                    presentation.arsenal_shot_light()
                } else {
                    0.
                },
            )?;
        } else {
            self.mesh.prepare(pose);
        }
        Ok(true)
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

    pub(super) fn draw(&self, pass: &RenderPass) {
        pass.bind_graphics_pipeline(&self.pipeline);
        pass.bind_vertex_buffers(0, &[BufferBinding::new().with_buffer(&self.vertices)]);
        pass.bind_fragment_samplers(
            0,
            &[TextureSamplerBinding::new()
                .with_texture(&self.skin)
                .with_sampler(&self.sampler)],
        );
        pass.draw_primitives(self.mesh.vertices.len(), 1, 0, 0);
    }
}
