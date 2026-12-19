//! Standalone SDL GPU smoke test and textured AWT1 viewer.
#![forbid(unsafe_code)]
#[path = "support/first_mesh.rs"]
mod first_mesh;

use sdl3::{
    event::Event,
    gpu::{
        ColorTargetInfo, DepthStencilTargetInfo, Device, LoadOp, SampleCount, ShaderFormat,
        StoreOp, TextureCreateInfo, TextureFormat, TextureType, TextureUsage,
    },
    keyboard::Keycode,
    pixels::Color,
    properties::{Properties, Setter},
};
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let driver = args
        .next()
        .ok_or("usage: gpu_foundation direct3d12|vulkan [--mesh|--check-assets]")?;
    let mode = args.next();
    if args.next().is_some() || !matches!(mode.as_deref(), None | Some("--mesh" | "--check-assets"))
    {
        return Err("expected --mesh or --check-assets".into());
    }
    let exe = std::env::current_exe()?;
    let root = exe
        .parent()
        .ok_or("executable has no parent")?
        .join("resources");
    let (extension, shader, format) = match driver.as_str() {
        "direct3d12" if root.join("first-mesh.vert.dxil").is_file() => (
            "dxil",
            "SDL.gpu.device.create.shaders.dxil",
            ShaderFormat::DXIL,
        ),
        "direct3d12" => (
            "dxbc",
            "SDL.gpu.device.create.shaders.dxbc",
            ShaderFormat::DXBC,
        ),
        "vulkan" => (
            "spv",
            "SDL.gpu.device.create.shaders.spirv",
            ShaderFormat::SPIRV,
        ),
        _ => return Err("unknown SDL GPU driver".into()),
    };
    let input = mode
        .as_ref()
        .map(|_| first_mesh::Inputs::load(&root, extension))
        .transpose()?;
    if mode.as_deref() == Some("--check-assets") {
        return Ok(());
    }

    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video
        .window("Arithmetic Warfare — First GPU Contact", 800, 600)
        .build()?;
    let properties = Properties::new()?;
    properties.set("SDL.gpu.device.create.name", driver.as_str())?;
    properties.set(shader, true)?;
    let gpu = Device::new_with_properties(properties)?;
    println!(
        "device created, forced backend={driver}, formats={:?}",
        gpu.get_shader_formats()
    );
    let gpu = gpu.with_window(&window)?;
    let (width, height) = window.size_in_pixels();
    println!("swapchain claimed: {width}x{height}");
    let mut depth = gpu.create_texture(
        TextureCreateInfo::new()
            .with_type(TextureType::_2D)
            .with_width(width)
            .with_height(height)
            .with_layer_count_or_depth(1)
            .with_num_levels(1)
            .with_sample_count(SampleCount::NoMultiSampling)
            .with_format(TextureFormat::D16Unorm)
            .with_usage(TextureUsage::DEPTH_STENCIL_TARGET),
    )?;
    println!("depth attachment created: D16Unorm");
    let mut scene = input
        .map(|input| first_mesh::Scene::prepare(&gpu, &window, input, format))
        .transpose()?;
    let mut events = sdl.event_pump()?;
    let started = Instant::now();
    let seconds = if scene.is_some() { 10 } else { 3 };
    let mut frames = 0;
    let mut stage = [Duration::ZERO; 5];
    while started.elapsed() < Duration::from_secs(seconds) {
        if events.poll_iter().any(|e| {
            matches!(
                e,
                Event::Quit { .. }
                    | Event::KeyDown {
                        keycode: Some(Keycode::Escape),
                        ..
                    }
            )
        }) {
            break;
        }
        let mut command = gpu.acquire_command_buffer()?;
        if let Some(scene) = scene.as_mut() {
            let now = Instant::now();
            match scene.update(&gpu, &mut command, started.elapsed().as_secs_f32()) {
                Ok(transfer) => {
                    stage[0] += now.elapsed().saturating_sub(transfer);
                    stage[1] += transfer;
                }
                Err(error) => {
                    command.cancel();
                    return Err(error);
                }
            }
        }
        match command.acquire_swapchain_texture(&window) {
            Ok(Some(swapchain)) => {
                if (swapchain.width(), swapchain.height()) != (width, height) {
                    command.submit()?;
                    return Err("drawable size changed during probe".into());
                }
                let color = ColorTargetInfo::default()
                    .with_texture(&swapchain)
                    .with_load_op(LoadOp::CLEAR)
                    .with_store_op(StoreOp::STORE)
                    .with_clear_color(Color::RGB(18, 42, 52));
                let attachment = DepthStencilTargetInfo::default()
                    .with_texture(&mut depth)
                    .with_clear_depth(1.)
                    .with_load_op(LoadOp::CLEAR);
                let before = Instant::now();
                let pass = match gpu.begin_render_pass(&command, &[color], Some(&attachment)) {
                    Ok(pass) => pass,
                    Err(error) => {
                        command.submit()?;
                        return Err(error.into());
                    }
                };
                if let Some(scene) = scene.as_ref() {
                    scene.draw(&pass);
                }
                gpu.end_render_pass(pass);
                stage[2] += before.elapsed();
                let before = Instant::now();
                let fence = command.submit_and_acquire_fence(&gpu)?;
                stage[3] += before.elapsed();
                let before = Instant::now();
                gpu.wait_fences(true, &[fence])?;
                stage[4] += before.elapsed();
                frames += 1;
            }
            Ok(None) => {
                command.cancel();
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(error) => {
                command.cancel();
                return Err(error.into());
            }
        }
    }
    drop(scene);
    drop(depth);
    drop(gpu);
    if frames == 0 {
        return Err("no swapchain frame completed".into());
    }
    for (name, time) in [
        "prepare_vertices_cpu",
        "transfer_encode_cpu",
        "render_encode_cpu",
        "submit_present_cpu",
        "fence_wait_cpu",
    ]
    .into_iter()
    .zip(stage)
    {
        println!("{name}_total_ms={:.3}", time.as_secs_f64() * 1000.);
    }
    println!(
        "submitted and fenced {frames} frames; released resources; GPU timestamps unavailable"
    );
    Ok(())
}
