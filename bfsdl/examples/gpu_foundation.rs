//! Standalone SDL GPU device, swapchain, depth attachment and fence smoke test.
#![forbid(unsafe_code)]

use sdl3::{
    event::Event,
    gpu::{
        ColorTargetInfo, DepthStencilTargetInfo, Device, LoadOp, SampleCount, StoreOp,
        TextureCreateInfo, TextureFormat, TextureType, TextureUsage,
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
        .ok_or("usage: gpu_foundation direct3d12|vulkan|metal")?;
    let shader = match driver.as_str() {
        "direct3d12" => "SDL.gpu.device.create.shaders.dxil",
        "vulkan" => "SDL.gpu.device.create.shaders.spirv",
        "metal" => "SDL.gpu.device.create.shaders.msl",
        _ => return Err("unknown SDL GPU driver".into()),
    };
    if args.next().is_some() {
        return Err("expected exactly one SDL GPU driver".into());
    }

    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let window = video
        .window("Arithmetic Warfare — GA-A", 640, 360)
        .build()?;
    let properties = Properties::new()?;
    properties.set("SDL.gpu.device.create.name", driver.as_str())?;
    // Clear operations require no shader. The capability selects the requested backend.
    properties.set(shader, true)?;
    let gpu = Device::new_with_properties(properties)?;
    println!(
        "device created, requested driver={driver}, formats={:?}",
        gpu.get_shader_formats()
    );
    let gpu = gpu.with_window(&window)?;
    let (width, height) = window.size_in_pixels();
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
    let mut events = sdl.event_pump()?;
    let started = Instant::now();
    let mut frames = 0;
    while frames < 30 && started.elapsed() < Duration::from_secs(5) {
        if events.poll_iter().any(|event| {
            matches!(
                event,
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
        match command.acquire_swapchain_texture(&window) {
            Ok(Some(swapchain)) => {
                if (swapchain.width(), swapchain.height()) != (width, height) {
                    command.submit()?;
                    return Err("swapchain size changed during fixed-size probe".into());
                }
                let color = ColorTargetInfo::default()
                    .with_texture(&swapchain)
                    .with_load_op(LoadOp::CLEAR)
                    .with_store_op(StoreOp::STORE)
                    .with_clear_color(Color::RGB(18, 72 + frames * 4, 92));
                let attachment = DepthStencilTargetInfo::default()
                    .with_texture(&mut depth)
                    .with_clear_depth(1.0)
                    .with_load_op(LoadOp::CLEAR);
                match gpu.begin_render_pass(&command, &[color], Some(&attachment)) {
                    Ok(pass) => gpu.end_render_pass(pass),
                    Err(error) => {
                        command.submit()?;
                        return Err(error.into());
                    }
                }
                let fence = command.submit_and_acquire_fence(&gpu)?;
                gpu.wait_fences(true, &[fence])?;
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
    drop(depth);
    drop(gpu);
    if frames == 0 {
        return Err("no swapchain frame completed".into());
    }
    println!("submitted and fenced {frames} frames; depth texture and device released");
    Ok(())
}
