//! GPU rendering of two instances of the original AWT1 bind-pose surface.
use sdl3::{gpu::*, video::Window};
use std::{
    error::Error,
    fs,
    path::Path,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const SIDE: u32 = 512;

#[derive(Clone, Copy)]
struct Source {
    position: [f32; 3],
    normal: [f32; 3],
    uv: [f32; 2],
}

pub struct Inputs {
    vertices: Vec<Source>,
    indices: Vec<u16>,
    rgb: Vec<u8>,
    vs: Vec<u8>,
    ps: Vec<u8>,
}

impl Inputs {
    pub fn load(root: &Path, extension: &str) -> Result<Self> {
        let mesh = fs::read(root.join("founder-runtime.mesh"))?;
        let rgb = fs::read(root.join("founder-skin.rgb"))?;
        let stride = 44usize;
        let start = 12 + 18 * 28;
        if mesh.len() < start || &mesh[..4] != b"AWT1" || rgb.len() != (SIDE * SIDE * 3) as usize {
            return Err("invalid AWT1 or 512x512 RGB resource".into());
        }
        let u32_at =
            |offset| u32::from_le_bytes(mesh[offset..offset + 4].try_into().unwrap()) as usize;
        let n = u32_at(4);
        let triangles = u32_at(8);
        if n == 0
            || n > u16::MAX as usize
            || triangles == 0
            || start + n * stride + triangles * 6 != mesh.len()
        {
            return Err("invalid mesh dimensions".into());
        }
        let vertices = mesh[start..start + n * stride]
            .chunks_exact(stride)
            .map(|v| {
                let read = |i: usize| f32::from_le_bytes(v[i * 4..i * 4 + 4].try_into().unwrap());
                Source {
                    position: [read(0), read(1), read(2)],
                    normal: [read(3), read(4), read(5)],
                    uv: [read(6), read(7)],
                }
            })
            .collect::<Vec<_>>();
        let indices = mesh[start + n * stride..]
            .chunks_exact(2)
            .map(|v| u16::from_le_bytes([v[0], v[1]]))
            .collect::<Vec<_>>();
        if indices.iter().any(|&i| usize::from(i) >= n)
            || vertices.iter().any(|v| {
                !v.position.into_iter().chain(v.normal).all(f32::is_finite)
                    || !v.uv.into_iter().all(|x| (0.0..=1.0).contains(&x))
            })
        {
            return Err("invalid geometry indices or coordinates".into());
        }
        let vs = fs::read(root.join(format!("first-mesh.vert.{extension}")))?;
        let ps = fs::read(root.join(format!("first-mesh.frag.{extension}")))?;
        let magic = if extension == "spv" {
            &[3, 2, 35, 7][..]
        } else {
            b"DXBC"
        };
        if !vs.starts_with(magic) || !ps.starts_with(magic) {
            return Err("invalid shader container".into());
        }
        println!("assets: {n} vertices, {triangles} triangles per instance, RGB 512x512, shaders={extension}");
        Ok(Self {
            vertices,
            indices,
            rgb,
            vs,
            ps,
        })
    }
}

pub struct Scene {
    source: Vec<Source>,
    vertices: Vec<[f32; 10]>,
    vertex_buffer: Buffer,
    index_buffer: Buffer,
    transfer: TransferBuffer,
    texture: Texture<'static>,
    sampler: Sampler,
    pipeline: GraphicsPipeline,
    indices: u32,
    encode: f32,
    aspect: f32,
}

fn transfer(gpu: &Device, size: u32) -> Result<TransferBuffer> {
    Ok(gpu
        .create_transfer_buffer()
        .with_size(size)
        .with_usage(TransferBufferUsage::UPLOAD)
        .build()?)
}

impl Scene {
    pub fn prepare(
        gpu: &Device,
        window: &Window,
        input: Inputs,
        format: ShaderFormat,
    ) -> Result<Self> {
        let started = Instant::now();
        let vs = gpu
            .create_shader()
            .with_code(format, &input.vs, ShaderStage::Vertex)
            .with_entrypoint(c"VSMain")
            .build()?;
        let ps = gpu
            .create_shader()
            .with_code(format, &input.ps, ShaderStage::Fragment)
            .with_entrypoint(c"PSMain")
            .with_samplers(1)
            .build()?;
        let target = gpu.get_swapchain_texture_format(window);
        let encode = if matches!(
            target,
            TextureFormat::R8g8b8a8UnormSrgb | TextureFormat::B8g8r8a8UnormSrgb
        ) {
            0.
        } else {
            1.
        };
        println!("swapchain format={target:?}; texture decode=sRGB; shader output encode={encode}");
        let attrs = [
            VertexElementFormat::Float3,
            VertexElementFormat::Float3,
            VertexElementFormat::Float2,
            VertexElementFormat::Float2,
        ]
        .into_iter()
        .zip([0, 12, 24, 32])
        .enumerate()
        .map(|(i, (kind, off))| {
            VertexAttribute::new()
                .with_location(i as u32)
                .with_buffer_slot(0)
                .with_format(kind)
                .with_offset(off)
        })
        .collect::<Vec<_>>();
        let pipeline = gpu
            .create_graphics_pipeline()
            .with_vertex_shader(&vs)
            .with_fragment_shader(&ps)
            .with_primitive_type(PrimitiveType::TriangleList)
            .with_vertex_input_state(
                VertexInputState::new()
                    .with_vertex_buffer_descriptions(&[VertexBufferDescription::new()
                        .with_slot(0)
                        .with_pitch(40)
                        .with_input_rate(VertexInputRate::Vertex)])
                    .with_vertex_attributes(&attrs),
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
        let texture = gpu.create_texture(
            TextureCreateInfo::new()
                .with_type(TextureType::_2D)
                .with_width(SIDE)
                .with_height(SIDE)
                .with_layer_count_or_depth(1)
                .with_num_levels(1)
                .with_format(TextureFormat::R8g8b8a8UnormSrgb)
                .with_usage(TextureUsage::SAMPLER),
        )?;
        let sampler = gpu.create_sampler(
            SamplerCreateInfo::new()
                .with_min_filter(Filter::Linear)
                .with_mag_filter(Filter::Linear),
        )?;
        let vertices = vec![[0.; 10]; input.vertices.len() * 2];
        let vertex_size = (vertices.len() * 40) as u32;
        let vertex_buffer = gpu
            .create_buffer()
            .with_size(vertex_size)
            .with_usage(BufferUsageFlags::VERTEX)
            .build()?;
        let index_size = (input.indices.len() * 2) as u32;
        let index_buffer = gpu
            .create_buffer()
            .with_size(index_size)
            .with_usage(BufferUsageFlags::INDEX)
            .build()?;
        let vertex_transfer = transfer(gpu, vertex_size)?;
        let index_transfer = transfer(gpu, index_size)?;
        let texture_transfer = transfer(gpu, SIDE * SIDE * 4)?;
        let mut dst = index_transfer.map::<u16>(gpu, false);
        dst.mem_mut().copy_from_slice(&input.indices);
        dst.unmap();
        let mut dst = texture_transfer.map::<u8>(gpu, false);
        for (rgba, rgb) in dst
            .mem_mut()
            .chunks_exact_mut(4)
            .zip(input.rgb.chunks_exact(3))
        {
            rgba.copy_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
        dst.unmap();
        println!(
            "prepare_cpu_ms={:.3}",
            started.elapsed().as_secs_f64() * 1000.
        );
        let upload = Instant::now();
        let mut command = gpu.acquire_command_buffer()?;
        let copy = match gpu.begin_copy_pass(&command) {
            Ok(copy) => copy,
            Err(error) => {
                command.cancel();
                return Err(error.into());
            }
        };
        copy.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&index_transfer),
            BufferRegion::new()
                .with_buffer(&index_buffer)
                .with_size(index_size),
            false,
        );
        copy.upload_to_gpu_texture(
            TextureTransferInfo::new().with_transfer_buffer(&texture_transfer),
            TextureRegion::new()
                .with_texture(&texture)
                .with_width(SIDE)
                .with_height(SIDE)
                .with_depth(1),
            false,
        );
        gpu.end_copy_pass(copy);
        let encoded = upload.elapsed();
        gpu.wait_fences(true, &[command.submit_and_acquire_fence(gpu)?])?;
        println!(
            "initial_upload_encode_cpu_ms={:.3} initial_upload_submit_wait_cpu_ms={:.3}",
            encoded.as_secs_f64() * 1000.,
            (upload.elapsed() - encoded).as_secs_f64() * 1000.
        );
        let (width, height) = window.size_in_pixels();
        Ok(Self {
            source: input.vertices,
            vertices,
            vertex_buffer,
            index_buffer,
            transfer: vertex_transfer,
            texture,
            sampler,
            pipeline,
            indices: input.indices.len() as u32,
            encode,
            aspect: height as f32 / width as f32,
        })
    }

    pub fn update(
        &mut self,
        gpu: &Device,
        command: &mut CommandBuffer,
        elapsed: f32,
    ) -> Result<Duration> {
        let (sin, cos) = (elapsed * 0.82).sin_cos();
        let yaw = |[x, y, z]: [f32; 3]| [x * cos + z * sin, y, z * cos - x * sin];
        let n = self.source.len();
        for (i, v) in self.vertices.iter_mut().enumerate() {
            let behind = i >= n;
            let src = self.source[i % n];
            let [x, y, z] = yaw(src.position);
            let [nx, ny, nz] = yaw(src.normal);
            *v = [
                x * self.aspect * 0.72 + if behind { 0.13 } else { -0.08 },
                y * 0.72,
                z * 0.20 + if behind { 0.68 } else { 0.30 },
                nx,
                ny,
                nz,
                src.uv[0],
                src.uv[1],
                behind as u8 as f32,
                self.encode,
            ];
        }
        let started = Instant::now();
        let mut mapped = self.transfer.map::<[f32; 10]>(gpu, false);
        mapped.mem_mut().copy_from_slice(&self.vertices);
        mapped.unmap();
        let copy = gpu.begin_copy_pass(command)?;
        copy.upload_to_gpu_buffer(
            TransferBufferLocation::new().with_transfer_buffer(&self.transfer),
            BufferRegion::new()
                .with_buffer(&self.vertex_buffer)
                .with_size((self.vertices.len() * 40) as u32),
            false,
        );
        gpu.end_copy_pass(copy);
        Ok(started.elapsed())
    }

    pub fn draw(&self, pass: &RenderPass) {
        pass.bind_graphics_pipeline(&self.pipeline);
        pass.bind_vertex_buffers(0, &[BufferBinding::new().with_buffer(&self.vertex_buffer)]);
        pass.bind_index_buffer(
            &BufferBinding::new().with_buffer(&self.index_buffer),
            IndexElementSize::_16BIT,
        );
        pass.bind_fragment_samplers(
            0,
            &[TextureSamplerBinding::new()
                .with_texture(&self.texture)
                .with_sampler(&self.sampler)],
        );
        // Submit the nearer hand first, so the later draw tests the depth buffer.
        pass.draw_indexed_primitives(self.indices, 1, 0, 0, 0);
        pass.draw_indexed_primitives(self.indices, 1, 0, self.source.len() as i32, 0);
    }
}
