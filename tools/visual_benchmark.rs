//! Headless native benchmark and captures from the production rasterizer.
#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "../bfsdl/src/ballistic_config.rs"]
mod ballistic_config;
#[cfg(test)]
#[path = "../bfsdl/src/ballistic_session.rs"]
mod ballistic_session;
#[cfg(test)]
#[path = "../bfsdl/src/ballistics.rs"]
mod ballistics;
#[path = "../bfsdl/src/enemy_config.rs"]
mod enemy_config;
#[cfg(test)]
#[path = "../bfsdl/src/enemy_rig.rs"]
mod enemy_rig;
#[cfg(test)]
#[path = "../bfsdl/src/environment_config.rs"]
mod environment_config;
#[cfg(test)]
#[path = "../bfsdl/src/identity_config.rs"]
mod identity_config;
#[cfg(test)]
#[path = "../bfsdl/src/regen_health.rs"]
mod regen_health;

#[cfg(test)]
#[path = "../bfsdl/src/bindings.rs"]
mod bindings;
#[path = "../bfsdl/src/bridge.rs"]
mod bridge;
#[path = "../bfsdl/src/combat_feedback.rs"]
mod combat_feedback;
#[cfg(test)]
#[path = "../bfsdl/src/combat_vfx.rs"]
mod combat_vfx;
#[path = "../bfvm/src/compiler.rs"]
mod compiler;
#[cfg(test)]
#[path = "../bfsdl/src/controls.rs"]
mod controls;
#[path = "../bfvm/src/diagnostics.rs"]
mod diagnostics;
#[path = "../bfsdl/src/hybrid.rs"]
mod hybrid;
#[path = "../bfvm/src/io.rs"]
mod io;
#[path = "../bfvm/src/ir.rs"]
mod ir;
#[path = "../bfsdl/src/graphics_profile.rs"]
mod graphics_profile;
#[path = "../bfsdl/src/gpu_scene.rs"]
mod gpu_scene;
#[path = "../bfsdl/src/industrial.rs"]
mod industrial;
#[path = "../bfsdl/src/materials.rs"]
mod materials;
#[path = "../bfvm/src/memory.rs"]
mod memory;
#[cfg(test)]
#[path = "../bfsdl/src/movement_config.rs"]
mod movement_config;
#[path = "../bfsdl/src/native.rs"]
mod native;
#[cfg(test)]
#[path = "../bfsdl/src/native_core.rs"]
mod native_core;
#[path = "../bfsdl/src/native_map.rs"]
mod native_map;
#[path = "../bfsdl/src/native_player.rs"]
mod native_player;
#[cfg(test)]
#[path = "../bfsdl/src/native_presentation.rs"]
mod native_presentation;
#[cfg(test)]
#[path = "../bfsdl/src/native_world.rs"]
mod native_world;
#[path = "../bfsdl/src/navigation.rs"]
mod navigation;
#[path = "../bfvm/src/optimizer.rs"]
mod optimizer;
#[path = "../bfvm/src/parser.rs"]
mod parser;
#[path = "../bfsdl/src/settings.rs"]
mod settings;
#[path = "../bfsdl/src/spatial.rs"]
mod spatial;
#[path = "../bfsdl/src/spatial_protocol.rs"]
mod spatial_protocol;
#[path = "../bfsdl/src/anatomy.rs"]
mod anatomy;
#[path = "../bfsdl/src/anatomy_rig.rs"]
mod anatomy_rig;
#[path = "../bfsdl/src/runtime_anatomy.rs"]
mod runtime_anatomy;
#[path = "../bfsdl/src/viewmodel.rs"]
mod viewmodel;
#[path = "../bfvm/src/vm.rs"]
mod vm;

use font8x8::{UnicodeFonts, BASIC_FONTS};
use std::{
    collections::VecDeque,
    error::Error,
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

#[derive(Default)]
struct Pipe {
    input: VecDeque<u8>,
    output: Vec<u8>,
    first_output: Option<Instant>,
    spatial_ns: u128,
    query_trace: Option<Vec<(u8, u8)>>,
    #[cfg(test)]
    motion_trace: Option<[u8; 3]>,
    feedback: Option<combat_feedback::Feedback>,
}

impl io::Device for Pipe {
    fn input(&mut self) -> std::io::Result<io::Input> {
        if spatial_protocol::is_host_request(&self.output) {
            return Ok(io::Input::Pending);
        }
        Ok(self
            .input
            .pop_front()
            .map_or(io::Input::Pending, io::Input::Byte))
    }

    fn output(&mut self, byte: u8) -> std::io::Result<()> {
        if self.output.is_empty() {
            self.first_output = Some(Instant::now());
        }
        self.output.push(byte);
        Ok(())
    }
}

fn pump_native(
    vm: &mut vm::Vm,
    program: &ir::Program,
    pipe: &mut Pipe,
    layout: &bridge::Layout,
    actors: &mut spatial_protocol::SpatialActors,
) -> Result<vm::Stop, Box<dyn std::error::Error>> {
    for _ in 0..4096 {
        let stop = vm.resume(program, pipe, 5_000_000, &mut ())?;
        let query =
            stop == vm::Stop::WaitingForInput && spatial_protocol::is_host_request(&pipe.output);
        if !query && pipe.feedback.is_none() {
            return Ok(stop);
        }
        let started = Instant::now();
        let world = layout.snapshot(vm.tape.bytes())?;
        if let Some(feedback) = &mut pipe.feedback {
            if let Some(index) = feedback.observe(&world) {
                actors.confirmed_hit(index, &world);
            }
        }
        if !query {
            return Ok(stop);
        }
        let reply = actors.service(&pipe.output, &world);
        #[cfg(test)]
        if let [b'B', b'F', b'S', 1, 4, active, recovery, ads] = pipe.output.as_slice() {
            pipe.motion_trace = Some([*active, *recovery, *ads]);
        }
        if let Some(feedback) = &mut pipe.feedback {
            feedback.query(&pipe.output, reply);
        }
        pipe.spatial_ns += started.elapsed().as_nanos();
        if let Some(trace) = &mut pipe.query_trace {
            trace.push((pipe.output[4], reply));
        }
        pipe.output.clear();
        pipe.input.push_front(reply);
    }
    Err("too many spatial requests in one batch".into())
}

fn scripted_lab_input(tick: usize) -> &'static [u8] {
    match tick % 240 {
        0 => &[132, 128, 137, 4, 129, 1],
        4 => &[137, 6],
        12 => &[129, 0, 137, 0],
        36 => &[131, 1],
        62 => &[131, 0, 132, 2, 129, 2],
        77 => &[129, 0],
        125 => &[132, 8],
        146 => &[132, 1],
        162 => &[132, 2],
        213 => &[132, 32],
        232 => &[132, 1],
        _ => &[],
    }
}

fn measure(label: &str, values: &mut [u128]) {
    if values.is_empty() {
        return;
    }
    values.sort_unstable();
    let middle = values.len() / 2;
    let median = if values.len() % 2 == 0 {
        (values[middle - 1] + values[middle]) / 2
    } else {
        values[middle]
    };
    println!(
        "{label}_median_ns={median} {label}_p95_ns={} {label}_p99_ns={} {label}_max_ns={}",
        values[(values.len() * 95).div_ceil(100) - 1],
        values[(values.len() * 99).div_ceil(100) - 1],
        values[values.len() - 1]
    );
}

fn trace_replay(
    source: &Path,
    input: &Path,
    output: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;

    let program = compiler::compile(&fs::read(source)?)?;
    let mut vm = vm::Vm::new(30_000)?;
    let mut pipe = Pipe {
        query_trace: Some(Vec::new()),
        ..Pipe::default()
    };
    if vm.run(&program, &mut pipe)? != vm::Stop::WaitingForInput {
        return Err("expected a BFN descriptor before input".into());
    }
    let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes())?;
    pipe.output.clear();
    let mut file = std::io::BufWriter::new(fs::File::create(output)?);
    writeln!(
        file,
        "offset,byte,tick,x,y,yaw,pitch,height_q8,velocity_q8,hud,actor_hp,actor_xy,queries,finished"
    )?;
    let mut actors = spatial_protocol::SpatialActors::default();
    for (index, byte) in fs::read(input)?.into_iter().enumerate() {
        pipe.input.push_back(byte);
        let stop = pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors)?;
        let world = layout.snapshot(vm.tape.bytes())?;
        writeln!(
            file,
            r#"{index},{byte},{},{},{},{},{},{},{},"{:?}","{:?}","{:?}","{:?}",{}"#,
            world.tick,
            world.x,
            world.y,
            world.yaw,
            world.pitch,
            world.vertical_position,
            world.vertical_velocity,
            world.hud,
            world.actors.map(|actor| actor.hp),
            actors.positions(&world),
            pipe.query_trace.as_ref().unwrap(),
            stop == vm::Stop::Finished,
        )?;
        pipe.query_trace.as_mut().unwrap().clear();
        if stop == vm::Stop::Finished {
            break;
        }
    }
    file.flush()?;
    println!("ending={:?}", String::from_utf8_lossy(&pipe.output));
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    if let [_, option, source, input, output] = args.as_slice() {
        if option == "--trace-replay" {
            return trace_replay(Path::new(source), Path::new(input), Path::new(output));
        }
    }
    if !(5..=6).contains(&args.len()) {
        return Err(
            "usage: visual_benchmark SOURCE classic|160|240|320|native160|native320|native640|native960 FRAMES CAPTURE.ppm|- [REPLAY]"
                .into(),
        );
    }
    let classic = args[2] == "classic";
    let native_rays = match args[2].as_str() {
        "native160" => Some(160),
        "native320" => Some(320),
        "native640" => Some(640),
        "native960" => Some(960),
        _ => None,
    };
    let width = match args[2].as_str() {
        "classic" | "160" => 160,
        "240" => 240,
        "320" | "native160" | "native320" => 320,
        "native640" => 640,
        "native960" => 960,
        _ => return Err("unsupported resolution".into()),
    };
    let size = (
        width,
        if width >= 640 {
            width * 9 / 16
        } else {
            width * 5 / 8
        },
    );
    let paced = std::env::var_os("BFENGINE_BENCH_PACED").is_some();
    if paced && native_rays.is_none() {
        return Err("paced mode requires Native and renders one frame per tick".into());
    }
    let high_refresh = paced && std::env::var_os("BFENGINE_BENCH_120").is_some();
    let scripted = paced && std::env::var_os("BFENGINE_BENCH_SCRIPTED").is_some();
    let trace_path = std::env::var_os("BFENGINE_BENCH_TRACE");
    let count: usize = args[3].parse()?;
    if count == 0 {
        return Err("FRAMES must be positive".into());
    }
    let code = fs::read(&args[1])?;
    let start = Instant::now();
    let program = compiler::compile(&code)?;
    let compile_ns = start.elapsed().as_nanos();
    let mut vm = vm::Vm::new(30_000)?;
    let mut pipe = Pipe::default();
    let mut renderer = native::Renderer::default();
    if let Some(value) = std::env::var_os("BFENGINE_BENCH_HOSTILITY") {
        renderer.limit_hostility_preview(value.to_string_lossy().parse().unwrap_or(4));
    }
    let native = if let Some(rays) = native_rays {
        if vm.resume(&program, &mut pipe, 5_000_000, &mut ())? != vm::Stop::WaitingForInput {
            return Err("Native core failed to initialize".into());
        }
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes())?;
        let bytes = pipe.output.len();
        pipe.output.clear();
        Some((layout, native::Lens::new(size, rays, 90.0)?, bytes))
    } else {
        None
    };
    pipe.input.extend([135, 1]);
    if let Some(replay) = args.get(5) {
        pipe.input.extend(fs::read(replay)?);
    }
    let mut spatial_actors = spatial_protocol::SpatialActors::default();
    spatial_actors.enable_gunplay_preview(std::env::var_os("BFENGINE_BENCH_GUNPLAY").is_some());
    let intelligence = std::env::var_os("BFENGINE_BENCH_INTELLIGENCE").is_some();
    if intelligence {
        spatial_actors.enable_combat_intelligence(true);
        renderer.combat_intelligence_preview = true;
        pipe.feedback = Some(combat_feedback::Feedback::default());
    }
    if let Some((layout, _, _)) = &native {
        pump_native(&mut vm, &program, &mut pipe, layout, &mut spatial_actors)?;
    } else {
        vm.run(&program, &mut pipe)?;
    }
    let mut buffer = Vec::new();
    let options = hybrid::Options {
        minimap: true,
        effects: true,
        monochrome: false,
    };
    let (mut update, mut render, mut decode, mut raster, mut total) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut payload = 0;
    let (mut projection, mut protocol) = (Vec::new(), Vec::new());
    let (mut casting, mut snapshot, mut viewmodel) = (Vec::new(), Vec::new(), Vec::new());
    let start = Instant::now();
    let period = Duration::from_nanos(if high_refresh { 8_333_333 } else { 16_666_667 });
    let repeat = intelligence && std::env::var_os("BFENGINE_BENCH_REPEAT").is_some();
    let capture_dir = std::env::var_os("BFENGINE_COMBAT_CAPTURE_DIR").map(std::path::PathBuf::from);
    let mut captured = [false; 5];
    let mut restarts = 0;
    let mut ticks = 0;
    let mut spatial = Vec::with_capacity(count);
    let mut actor_raster = Vec::with_capacity(count);
    let mut trace = Vec::with_capacity(count);
    let mut scene: [Vec<u128>; 3] = std::array::from_fn(|_| Vec::with_capacity(count));
    let mut intervals = Vec::with_capacity(count);
    let mut previous_start = None;
    let mut growth_frames = 0;
    let mut late = 0;
    let mut frame_start_delay = Vec::new();
    let show_hitboxes = std::env::var_os("BFENGINE_BENCH_HITBOXES").is_some();
    let layered_viewmodel = std::env::var_os("BFENGINE_BENCH_LAYERED").is_some();
    for frame in 0..count {
        if paced {
            let deadline = start + period * frame as u32;
            if let Some(wait) = deadline.checked_duration_since(Instant::now()) {
                thread::sleep(wait);
            }
            let delay = Instant::now().saturating_duration_since(deadline);
            frame_start_delay.push(delay.as_nanos());
            late += usize::from(delay >= period);
        }
        let frame_started = Instant::now();
        if let Some(previous) = previous_start.replace(frame_started) {
            intervals.push(frame_started.duration_since(previous).as_nanos());
        }
        let before = (buffer.capacity(), renderer.buffer_capacities());
        pipe.spatial_ns = 0;
        let due = if !paced {
            2
        } else {
            u8::from(!high_refresh || frame % 2 == 0)
        };
        if due != 0 {
            if scripted {
                pipe.input.extend(scripted_lab_input(ticks));
            }
            pipe.input.extend([128, due]);
            ticks += usize::from(due);
        }
        let stop = if let Some((layout, _, _)) = &native {
            pump_native(&mut vm, &program, &mut pipe, layout, &mut spatial_actors)?
        } else {
            vm.run(&program, &mut pipe)?
        };
        if repeat && stop == vm::Stop::Finished {
            vm = vm::Vm::new(30_000)?;
            pipe = Pipe::default();
            spatial_actors = spatial_protocol::SpatialActors::default();
            spatial_actors.enable_combat_intelligence(true);
            spatial_actors
                .enable_gunplay_preview(std::env::var_os("BFENGINE_BENCH_GUNPLAY").is_some());
            let (layout, _, _) = native.as_ref().ok_or("repeat requires a Native artifact")?;
            if vm.resume(&program, &mut pipe, 5_000_000, &mut ())? != vm::Stop::WaitingForInput {
                return Err("Native core failed to reinitialize".into());
            }
            bridge::Layout::decode(&pipe.output, vm.tape.bytes())?;
            pipe.output.clear();
            pipe.input.extend([135, 1]);
            pipe.feedback = Some(combat_feedback::Feedback::default());
            restarts += 1;
        } else if stop != vm::Stop::WaitingForInput {
            return Err("scenario ended before benchmark completed".into());
        }
        update.push(frame_started.elapsed().as_nanos());
        if let Some((layout, lens, _)) = native.as_ref() {
            let started = Instant::now();
            let world = layout.snapshot(vm.tape.bytes())?;
            snapshot.push(started.elapsed().as_nanos());
            let started = Instant::now();
            let dda = if spatial_actors.active() {
                let lens = native::Lens::new(
                    size,
                    native_rays.unwrap(),
                    90.0 - spatial_actors.ads_visual * 12.0,
                )?;
                renderer.draw_with_pose(
                    &world,
                    lens,
                    options,
                    &mut buffer,
                    |ch| BASIC_FONTS.get(ch),
                    native::RenderPose {
                        origin: (f64::from(world.x) / 16.0, f64::from(world.y) / 16.0),
                        eye_subunits: world.eye_subunits(),
                        hitboxes: show_hitboxes,
                        kinetic_weapon: Some(native::WeaponPose {
                            sprint: spatial_actors.sprint_visual,
                            sliding: spatial_actors.sliding,
                            ads: spatial_actors.ads_visual,
                            rifle_recoil: spatial_actors.rifle_recoil(),
                            vibration: 0.40,
                            layered_viewmodel,
                            spread: spatial_actors.gunplay_reticle(&world),
                            ..native::WeaponPose::default()
                        }),
                        enemies: spatial_actors.positions(&world),
                    },
                )
            } else {
                renderer.draw(&world, *lens, options, &mut buffer, |ch| {
                    BASIC_FONTS.get(ch)
                })
            };
            if let Some(feedback) = &pipe.feedback {
                feedback.draw(&mut buffer, size, !options.effects, options.monochrome);
            }
            let render_elapsed = started.elapsed();
            if let (Some(directory), Some(feedback)) = (&capture_dir, &pipe.feedback) {
                let [damage, directed, hit] = feedback.visible_events();
                let candidates = [
                    ("inicio", frame == 0),
                    (
                        "ataque",
                        world.actors.iter().any(|a| a.phase == 2 && a.timer != 0),
                    ),
                    ("dano-direccional", damage && directed),
                    ("impacto", hit),
                    ("salud-critica", world.hud[0] == 1),
                ];
                for (index, (name, ready)) in candidates.into_iter().enumerate() {
                    if ready && !captured[index] {
                        let mut ppm = format!("P6\n{} {}\n255\n", size.0, size.1).into_bytes();
                        ppm.extend(&buffer);
                        fs::write(directory.join(format!("{name}.ppm")), ppm)?;
                        captured[index] = true;
                    }
                }
            }
            let changed = before != (buffer.capacity(), renderer.buffer_capacities());
            growth_frames += usize::from(changed);
            spatial.push(pipe.spatial_ns);
            actor_raster.push(renderer.actor_raster_time().as_nanos());
            casting.push(dda.as_nanos());
            viewmodel.push(renderer.viewmodel_time().as_nanos());
            raster.push(render_elapsed.saturating_sub(dda).as_nanos());
            total.push(frame_started.elapsed().as_nanos());
            let [floor, walls, hud] = renderer.scene_times().map(|stage| stage.as_nanos());
            for (stages, sample) in scene.iter_mut().zip([floor, walls, hud]) {
                stages.push(sample);
            }
            if trace_path.is_some() {
                trace.push([
                    frame as u128,
                    frame_start_delay.last().copied().unwrap_or(0),
                    *update.last().unwrap(),
                    pipe.spatial_ns,
                    *snapshot.last().unwrap(),
                    dda.as_nanos(),
                    *actor_raster.last().unwrap(),
                    *viewmodel.last().unwrap(),
                    *raster.last().unwrap(),
                    *total.last().unwrap(),
                    u128::from(changed),
                    floor,
                    walls,
                    hud,
                ]);
            }
            continue;
        }
        let started = Instant::now();
        pipe.first_output = None;
        pipe.input.push_back(133);
        vm.run(&program, &mut pipe)?;
        let generated = Instant::now();
        render.push(generated.duration_since(started).as_nanos());
        if let Some(first) = pipe.first_output {
            projection.push(first.duration_since(started).as_nanos());
            protocol.push(generated.duration_since(first).as_nanos());
        }
        payload = pipe.output.len();
        if !classic {
            let started = Instant::now();
            let frame = hybrid::decode(&pipe.output)?;
            decode.push(started.elapsed().as_nanos());
            let started = Instant::now();
            hybrid::compose(&frame, size, options, &mut buffer, |ch| BASIC_FONTS.get(ch));
            raster.push(started.elapsed().as_nanos());
        }
        pipe.output.clear();
        total.push(frame_started.elapsed().as_nanos());
    }
    println!("frames={count} compile_ns={compile_ns} source_bytes={} retained_vm_bytes={} payload_bytes={payload}",
             code.len(), program.retained_bytes() + vm.tape.bytes().len());
    measure("simulation", &mut update);
    if let Some((_, _, bytes)) = native {
        println!(
            "descriptor_bytes={bytes} rays={} elapsed_ms={} late_deadlines={late}",
            native_rays.unwrap(),
            start.elapsed().as_millis()
        );
        let seconds = start.elapsed().as_secs_f64();
        println!("average_fps={:.2}", count as f64 / seconds);
        if paced {
            measure("frame_start_delay", &mut frame_start_delay);
        }
        println!("ticks={ticks} buffer_growth_frames={growth_frames} restarts={restarts}");
        measure("spatial_host", &mut spatial);
        measure("actor_raster", &mut actor_raster);
        measure("native_snapshot", &mut snapshot);
        measure("native_dda", &mut casting);
        measure("viewmodel", &mut viewmodel);
        measure("start_interval", &mut intervals);
        for (name, samples) in ["floor_and_sky", "walls", "hud_and_reticle"]
            .into_iter()
            .zip(&mut scene)
        {
            measure(name, samples);
        }
    } else {
        measure("render_and_protocol", &mut render);
        measure("brainfuck_projection", &mut projection);
        measure("brainfuck_protocol", &mut protocol);
    }
    if !classic {
        if native_rays.is_none() {
            measure("decode", &mut decode);
        }
        measure("raster", &mut raster);
        if args[4] != "-" {
            let mut ppm = format!("P6\n{} {}\n255\n", size.0, size.1).into_bytes();
            ppm.extend(buffer);
            fs::write(Path::new(&args[4]), ppm)?;
        }
    }
    measure("total", &mut total);
    if let Some(path) = trace_path {
        use std::io::Write;
        let mut file = std::io::BufWriter::new(fs::File::create(path)?);
        writeln!(file, "frame,start_delay_ns,simulation_ns,spatial_ns,snapshot_ns,dda_ns,actor_raster_ns,viewmodel_ns,raster_ns,total_ns,buffer_growth,floor_ns,walls_ns,hud_ns")?;
        for [f, delay, sim, spatial, snapshot, dda, actor, viewmodel, raster, total, growth, floor, walls, hud] in
            trace
        {
            writeln!(file, "{f},{delay},{sim},{spatial},{snapshot},{dda},{actor},{viewmodel},{raster},{total},{growth},{floor},{walls},{hud}")?;
        }
        file.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    #[ignore = "manual matched headless benchmark using Gunplay Lab"]
    fn native_awakening_headless_benchmark() {
        use crate::{
            native_presentation::Presentation,
            native_world::{Lab, TickInput},
        };
        let dir = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let program =
            compiler::compile(&fs::read(Path::new(&dir).join("gunplay-lab-550.bf")).unwrap())
                .unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe {
            feedback: Some(combat_feedback::Feedback::default()),
            ..Pipe::default()
        };
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut host = spatial_protocol::SpatialActors::default();
        host.enable_gunplay_preview(true);
        host.enable_combat_intelligence(true);
        let mut renderer = native::Renderer::default();
        renderer.enable_hostility_preview(true);
        renderer.combat_intelligence_preview = true;
        let mut lab = Lab::gunplay().unwrap();
        let mut presentation = Presentation::default();
        let size = (960, 540);
        let lens = native::Lens::new(size, 960, 90.0).unwrap();
        let options = hybrid::Options {
            minimap: true,
            effects: true,
            monochrome: false,
        };
        let mut historical_rgb = Vec::new();
        let mut native_rgb = Vec::new();
        let start = Instant::now();
        let mut samples: [Vec<u128>; 6] = std::array::from_fn(|_| Vec::with_capacity(120));
        for tick in 1..=130 {
            let stamp = start + Duration::from_nanos(16_666_667 * tick);
            let t = Instant::now();
            pipe.input.extend([128, 1]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                vm::Stop::WaitingForInput
            );
            let world = layout.snapshot(vm.tape.bytes()).unwrap();
            let historical_sim = t.elapsed();
            let t = Instant::now();
            renderer.draw_with_pose(
                &world,
                lens,
                options,
                &mut historical_rgb,
                |ch| BASIC_FONTS.get(ch),
                native::RenderPose {
                    origin: (f64::from(world.x) / 16.0, f64::from(world.y) / 16.0),
                    eye_subunits: world.eye_subunits(),
                    enemies: host.positions(&world),
                    hitboxes: false,
                    kinetic_weapon: Some(native::WeaponPose {
                        spread: host.gunplay_reticle(&world),
                        vibration: 0.4,
                        ..native::WeaponPose::default()
                    }),
                },
            );
            pipe.feedback
                .as_ref()
                .unwrap()
                .draw(&mut historical_rgb, size, false, false);
            let historical_render = t.elapsed();
            let t = Instant::now();
            presentation.step(&mut lab, TickInput::default(), stamp);
            let native_sim = t.elapsed();
            let t = Instant::now();
            presentation
                .draw(
                    &lab,
                    size,
                    960,
                    90.0,
                    options,
                    &mut native_rgb,
                    |ch| BASIC_FONTS.get(ch),
                    stamp,
                    false,
                    false,
                    (0.0, 0.0),
                    0.4,
                    false,
                    (0, 0),
                )
                .unwrap();
            let native_render = t.elapsed();
            assert_eq!(lab.combat().snapshot().health, world.hud[0], "tick {tick}");
            for (id, _, body, hp) in lab.actors() {
                assert_eq!(hp, world.actors[id.0].hp, "tick {tick}, actor {}", id.0);
                assert_eq!(
                    (
                        f64::from(body.center.x) / 256.0,
                        f64::from(body.center.y) / 256.0
                    ),
                    host.positions(&world)[id.0],
                    "tick {tick}, actor {}",
                    id.0
                );
            }
            if tick > 10 {
                for (values, value) in samples.iter_mut().zip([
                    historical_sim,
                    historical_render,
                    historical_sim + historical_render,
                    native_sim,
                    native_render,
                    native_sim + native_render,
                ]) {
                    values.push(value.as_nanos());
                }
            }
        }
        for (name, values) in [
            "bfvm_sim",
            "bfvm_draw",
            "bfvm_total",
            "rust_sim",
            "rust_draw",
            "rust_total",
        ]
        .into_iter()
        .zip(&mut samples)
        {
            measure(name, values);
        }
        if let Some(directory) = std::env::var_os("AW_NATIVE_EVIDENCE_DIR") {
            for (name, pixels) in [
                ("historico.ppm", historical_rgb),
                ("rust-hud.ppm", native_rgb),
            ] {
                let mut image = b"P6\n960 540\n255\n".to_vec();
                image.extend_from_slice(&pixels);
                fs::write(Path::new(&directory).join(name), image).unwrap();
            }
        }
        println!("mode=headless resolution=960x540 warmup=10 measured=120 schedule=60 inputs=idle");
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn native_lab_matches_confirmed_rifle_and_knife_damage() {
        use crate::{
            native_core::{EntityId, Input, Weapon},
            native_player::PlayerInput,
            native_world::{Lab, TickInput},
        };
        let dir = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&dir).join("gunplay-lab-550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        for (weapon, edge) in [(Weapon::Rifle, 128), (Weapon::Knife, 32)] {
            let mut vm = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe {
                feedback: Some(combat_feedback::Feedback::default()),
                ..Pipe::default()
            };
            assert_eq!(
                vm.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut host = spatial_protocol::SpatialActors::default();
            host.enable_gunplay_preview(true);
            host.enable_combat_intelligence(true);
            let mut lab = Lab::gunplay().unwrap();
            let mut landed = false;
            for tick in 1..=220 {
                let state = lab.player();
                let (_, _, body, _) = lab.actors().next().unwrap();
                let dx = body.center.x - state.position.x;
                let dy = body.center.y - state.position.y;
                let yaw = (f64::from(dy).atan2(f64::from(dx)) * 256.0 / std::f64::consts::TAU)
                    .round() as i32 as u8;
                let delta = yaw.wrapping_sub(state.yaw) as i8;
                let in_reach = dx * dx + dy * dy <= 190 * 190;
                let forward = weapon == Weapon::Knife && !in_reach;
                let fire = tick > 16 && (weapon == Weapon::Rifle || in_reach);
                let crouch = weapon == Weapon::Rifle || in_reach;
                let select = (tick == 1).then_some(weapon);
                lab.step(
                    TickInput {
                        player: PlayerInput {
                            yaw_delta: delta,
                            forward,
                            crouch,
                            ..PlayerInput::default()
                        },
                        combat: Input {
                            fire,
                            select,
                            ..Input::default()
                        },
                        interact: false,
                    },
                    |_| {},
                );
                pipe.input.extend([
                    130,
                    delta as u8,
                    0,
                    129,
                    u8::from(forward),
                    137,
                    2 * u8::from(crouch),
                    131,
                    u8::from(fire),
                ]);
                if select.is_some() {
                    pipe.input.extend([132, edge]);
                }
                pipe.input.extend([128, 1]);
                assert_eq!(
                    pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let bf = layout.snapshot(vm.tape.bytes()).unwrap();
                let native = lab.combat().weapon();
                let hp = lab.combat().target_health(EntityId(0)).unwrap();
                assert_eq!(
                    (hp, native.magazine, native.reserve),
                    (bf.actors[0].hp, bf.hud[9], bf.hud[10]),
                    "{weapon:?}, first divergent tick {tick}"
                );
                if hp < 2 {
                    landed = true;
                }
                if hp == 0 {
                    break;
                }
            }
            assert!(landed, "{weapon:?} replay must confirm damage");
        }
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn native_world_matches_lab_pickups_collision_and_door_by_tick() {
        use crate::{
            native_map::Tile,
            native_player::PlayerInput,
            native_world::{Lab, TickInput},
        };
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&directory).join("gunplay-lab-550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe::default();
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut actors = spatial_protocol::SpatialActors::default();
        actors.enable_combat_intelligence(true);
        let mut lab = Lab::gunplay().unwrap();
        let mut opened = false;
        for tick in 1..=112 {
            let select = (tick == 55).then_some(native_core::Weapon::Shotgun);
            let input = TickInput {
                player: PlayerInput {
                    forward: true,
                    ..PlayerInput::default()
                },
                combat: native_core::Input {
                    select,
                    ..native_core::Input::default()
                },
                interact: true,
            };
            lab.step(input, |event| {
                opened |= matches!(event, crate::native_world::WorldEvent::DoorOpened { .. })
            });
            pipe.input.extend([
                129,
                1,
                132,
                4 | if select.is_some() { 16 } else { 0 },
                128,
                1,
            ]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors).unwrap(),
                vm::Stop::WaitingForInput
            );
            let bf = layout.snapshot(vm.tape.bytes()).unwrap();
            let player = lab.player();
            let weapon = lab.combat().weapon();
            assert_eq!(
                (
                    player.position.x,
                    player.position.y,
                    lab.has_key(),
                    weapon.weapon.slot(),
                    weapon.magazine,
                    weapon.reserve
                ),
                (
                    i32::from(bf.x) * 16,
                    i32::from(bf.y) * 16,
                    bf.hud[2] != 0,
                    usize::from(bf.hud[1]),
                    bf.hud[9],
                    bf.hud[10]
                ),
                "first divergent tick {tick}"
            );
            for x in [4, 5, 6, 8, 10] {
                let historical = bf.tile(x, 7);
                let actual = lab.map().tile(x, 7);
                let native = match actual {
                    Tile::Door => b'D',
                    Tile::Ammo => b'A',
                    Tile::Shotgun => b'G',
                    Tile::Shells => b'C',
                    Tile::Key => b'K',
                    Tile::Floor => 0,
                    _ => panic!("unexpected resource at {x}"),
                };
                assert_eq!(
                    native,
                    if historical == b'.' { 0 } else { historical },
                    "first divergent tick {tick} at ({x},7)"
                );
            }
        }
        assert!(opened);
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn native_switch_and_cadence_match_rifle_and_knife() {
        use crate::native_core::{CombatCore, Input, Weapon};
        let path = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let program =
            compiler::compile(&fs::read(Path::new(&path).join("gunplay-lab-550.bf")).unwrap())
                .unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe {
            query_trace: Some(Vec::new()),
            ..Pipe::default()
        };
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut host = spatial_protocol::SpatialActors::default();
        let mut core = CombatCore::with_inventory(
            5,
            Weapon::Pistol,
            [Some((6, 12)), None, Some((0, 0)), Some((30, 60))],
            [],
        )
        .unwrap();
        let (mut rifle, mut knife) = (0, 0);
        for tick in 1..=118 {
            let (select, edge) = match tick {
                1 => (Some(Weapon::Rifle), 128),
                91 => (Some(Weapon::Knife), 32),
                _ => (None, 0),
            };
            let fire = (1..=30).contains(&tick) || (91..=118).contains(&tick);
            let reload = tick == 32;
            pipe.input.extend([
                132,
                if reload { 2 } else { edge },
                131,
                u8::from(fire),
                128,
                1,
            ]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                vm::Stop::WaitingForInput
            );
            let queries = pipe.query_trace.as_mut().unwrap();
            let expected_attack = queries.iter().any(|(opcode, _)| matches!(opcode, 7 | 8));
            queries.clear();
            let mut actual_attack = false;
            core.step(
                Input {
                    fire,
                    reload,
                    select,
                    paused: false,
                },
                || None,
                |event| {
                    if let crate::native_core::Event::Attack { weapon } = event {
                        actual_attack = true;
                        if weapon == Weapon::Rifle {
                            rifle += 1;
                        }
                        if weapon == Weapon::Knife {
                            knife += 1;
                        }
                    }
                },
            );
            let observed = layout.snapshot(vm.tape.bytes()).unwrap();
            let state = core.weapon();
            let slot = match state.weapon {
                Weapon::Pistol => 0,
                Weapon::Shotgun => 1,
                Weapon::Knife => 2,
                Weapon::Rifle => 3,
            };
            assert_eq!(
                (
                    slot,
                    state.magazine,
                    state.reserve,
                    state.reload_remaining != 0,
                    actual_attack
                ),
                (
                    observed.hud[1],
                    observed.hud[9],
                    observed.hud[10],
                    observed.hud[5] != 0,
                    expected_attack
                ),
                "tick {tick}"
            );
        }
        assert!(rifle > 1 && knife > 0);
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn native_player_matches_brainfuck_movement_and_jump() {
        use crate::native_core::{CombatCore, Input, Weapon};
        use crate::native_player::{JumpProfile, Player, PlayerInput};
        use crate::spatial::Point;

        let fixtures = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&fixtures).join("gunplay-lab-550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe {
            query_trace: Some(Vec::new()),
            ..Pipe::default()
        };
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let initial = layout.snapshot(vm.tape.bytes()).unwrap();
        let position = |x: u16, y: u16| Point {
            x: i32::from(x) * 16,
            y: i32::from(y) * 16,
        };
        let mut player = Player::new(
            position(initial.x, initial.y),
            initial.yaw,
            JumpProfile::Ms550,
            768,
        )
        .unwrap();
        let mut combat = CombatCore::new(5, Weapon::Pistol, 6, 12, []).unwrap();
        let mut host = spatial_protocol::SpatialActors::default();
        let (mut collisions, mut slews, mut wall_slides) = (0, 0, 0);
        for tick in 1..=270 {
            let (held, stance): (u8, u8) = match tick {
                1..=12 => (1, 0),
                13..=23 => (4, 0),
                24..=38 => (5, 0),
                39..=50 => (1, 4),
                51..=64 => (1, 6),
                65..=76 => (1, 2),
                77..=111 => (0, 0),
                112..=124 => (16, 0),
                125..=245 => (2, 0),
                246..=260 => (10, 0),
                261..=265 => (0, 8),
                _ => (0, 9),
            };
            let yaw = if tick == 125 { 13 } else { 0 };
            let jump = tick == 77;
            let pitch = if tick == 113 { -4 } else { 0 };
            let input = PlayerInput {
                forward: held & 1 != 0,
                back: held & 2 != 0,
                left: held & 4 != 0,
                right: held & 8 != 0,
                turn_left: held & 16 != 0,
                turn_right: held & 32 != 0,
                guard: stance & 1 != 0,
                crouch: stance & 2 != 0,
                sprint: stance & 4 != 0,
                ads: stance & 8 != 0,
                jump,
                yaw_delta: yaw,
                pitch_delta: pitch,
                ..PlayerInput::default()
            };
            let fire = (39..=76).contains(&tick);
            let world_before = layout.snapshot(vm.tape.bytes()).unwrap();
            combat.step_player(
                &mut player,
                input,
                Input {
                    fire,
                    ..Input::default()
                },
                |body| body.fits(&|x, y| matches!(world_before.tile(x, y), b'#' | b'D')),
                |_| None,
                |_| {},
            );
            pipe.input
                .extend([129, held, 137, stance, 131, u8::from(fire)]);
            if yaw != 0 {
                pipe.input.extend([130, yaw as u8, 0]);
            }
            if pitch != 0 {
                pipe.input.extend([138, (-pitch) as u8]);
            }
            if jump {
                pipe.input.extend([132, 64]);
            }
            pipe.input.extend([128, 1]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                vm::Stop::WaitingForInput
            );
            let world = layout.snapshot(vm.tape.bytes()).unwrap();
            let state = player.snapshot();
            let query = pipe.query_trace.as_mut().unwrap();
            let (_, sprint, recovery, ads) =
                (state.position, state.sprint, state.recovery, state.ads);
            if query.contains(&(6, 1)) {
                collisions += 1;
                if state.velocity.x != 0 || state.velocity.y != 0 {
                    wall_slides += 1;
                }
            }
            if state.velocity.x != 0 && state.velocity.y != 0 {
                slews += 1;
            }
            assert_eq!(
                (
                    state.position,
                    state.yaw,
                    state.pitch,
                    state.height,
                    state.vertical_velocity,
                    state.eye,
                    state.body_height,
                    combat.snapshot().magazine
                ),
                (
                    position(world.x, world.y),
                    world.yaw,
                    world.pitch,
                    world.vertical_position,
                    world.vertical_velocity,
                    world.spatial_eye(),
                    if world.spatial_eye() - world.vertical_position == 112 {
                        144
                    } else {
                        256
                    },
                    world.hud[9]
                ),
                "tick {tick}, input {input:?}, sprint={sprint}, recovery={recovery}, ads={ads}"
            );
            query.clear();
            assert_eq!(
                pipe.motion_trace.take(),
                Some([
                    if state.slide > 0 {
                        2
                    } else {
                        u8::from(state.sprint)
                    },
                    state.recovery,
                    u8::from(state.ads),
                ]),
                "motion flags at tick {tick}"
            );
            assert_eq!(state.guard, world.hud[3] != 0);
        }
        assert!(
            collisions > 0 && slews > 0 && wall_slides > 0,
            "collisions={collisions}, diagonal_steps={slews}"
        );
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn native_pistol_slice_matches_brainfuck_tick_by_tick() {
        use crate::native_core as core;
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&directory).join("gunplay-lab-550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe {
            query_trace: Some(Vec::new()),
            ..Pipe::default()
        };
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let initial = layout.snapshot(vm.tape.bytes()).unwrap();
        assert_eq!(
            (
                initial.hud[0],
                initial.hud[1],
                initial.hud[9],
                initial.hud[10]
            ),
            (5, 0, 6, 12)
        );
        let initial_targets = initial.actors.map(|actor| actor.hp);
        let mut native =
            core::CombatCore::new(5, core::Weapon::Pistol, 6, 12, initial_targets).unwrap();
        let mut host = spatial_protocol::SpatialActors::default();
        let mut damage = 0;
        let mut dry = 0;
        let mut reloads = 0;
        pipe.input.extend([130, 237, 0, 131, 1]);
        for tick in 1..=160 {
            let reload = tick == 76;
            match tick {
                76 => pipe.input.extend([131, 0, 132, 2]),
                122 => pipe.input.extend([131, 1]),
                _ => {}
            }
            let input = core::Input {
                fire: tick < 76 || tick >= 122,
                reload,
                paused: false,
                select: None,
            };
            pipe.input.extend([128, 1]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                vm::Stop::WaitingForInput
            );
            let world = layout.snapshot(vm.tape.bytes()).unwrap();
            let queries = pipe.query_trace.as_mut().unwrap();
            let reply = queries
                .iter()
                .find(|(opcode, _)| *opcode == 3)
                .map(|(_, reply)| *reply);
            queries.clear();
            native.step(
                input,
                || {
                    let reply =
                        reply.expect("native requested aim at a different tick from Brainfuck");
                    (reply & 15).checked_sub(1).map(|id| core::Hit {
                        target: core::EntityId(usize::from(id)),
                        band: core::RangeBand::Near,
                    })
                },
                |event| match event {
                    core::Event::Damage { .. } => damage += 1,
                    core::Event::ReloadCompleted { .. } => reloads += 1,
                    core::Event::DryFire => dry += 1,
                    _ => {}
                },
            );
            let expected = core::Snapshot {
                tick: u64::from(world.tick),
                health: world.hud[0],
                magazine: world.hud[9],
                reserve: world.hud[10],
                reloading: world.hud[5] != 0,
            };
            core::compare(input, expected, native.snapshot()).unwrap();
            for (index, actor) in world.actors.into_iter().enumerate() {
                assert_eq!(
                    native.target_health(core::EntityId(index)),
                    Some(actor.hp),
                    "target {index} at tick {tick}"
                );
            }
        }
        assert!(damage > 0 && dry > 0 && reloads == 1);
    }

    #[test]
    #[ignore = "requires the generated experimental Gunplay Lab"]
    fn gunplay_replay_remains_identical_at_30_60_and_120_presentations() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&directory).join("gunplay-lab-550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let run = |hz, intelligence: bool| {
            let mut vm = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe {
                query_trace: Some(Vec::new()),
                feedback: intelligence.then(combat_feedback::Feedback::default),
                ..Pipe::default()
            };
            assert_eq!(
                vm.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut host = spatial_protocol::SpatialActors::default();
            host.enable_gunplay_preview(true);
            host.enable_combat_intelligence(intelligence);
            let mut raster = native::Renderer::default();
            raster.enable_hostility_preview(hz == 120);
            raster.combat_intelligence_preview = intelligence;
            let lens = native::Lens::new((160, 100), 160, 90.0).unwrap();
            let mut pixels = Vec::new();
            let mut radii = Vec::new();
            let mut snapshots = Vec::new();
            let mut paused_at = 0;
            let mut frames = 0;
            for tick in 0..240 {
                pipe.input.extend(scripted_lab_input(tick));
                let extra: &[u8] = match tick {
                    32 => &[137, 8],
                    48 => &[134],
                    54 => &[134, 137, 0],
                    _ => &[],
                };
                pipe.input.extend(extra);
                pipe.input.extend([128, 1]);
                assert_eq!(
                    pump_native(&mut vm, &program, &mut pipe, &layout, &mut host).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let world = layout.snapshot(vm.tape.bytes()).unwrap();
                if tick == 48 {
                    paused_at = world.tick;
                }
                if (49..54).contains(&tick) {
                    assert_eq!(world.tick, paused_at);
                }
                let spread = host.gunplay_reticle(&world);
                radii.push(spread);
                snapshots.push((
                    world.hud,
                    world.actors.map(|actor| actor.hp),
                    host.positions(&world),
                ));
                let draws = (tick + 1) * hz / 60 - tick * hz / 60;
                for _ in 0..draws {
                    raster.draw_with_pose(
                        &world,
                        lens,
                        hybrid::Options {
                            minimap: true,
                            effects: true,
                            monochrome: false,
                        },
                        &mut pixels,
                        |ch| BASIC_FONTS.get(ch),
                        native::RenderPose {
                            origin: (f64::from(world.x) / 16.0, f64::from(world.y) / 16.0),
                            eye_subunits: world.eye_subunits(),
                            enemies: host.positions(&world),
                            hitboxes: false,
                            kinetic_weapon: Some(native::WeaponPose {
                                sprint: host.sprint_visual,
                                sliding: host.sliding,
                                ads: host.ads_visual,
                                spread,
                                ..Default::default()
                            }),
                        },
                    );
                    frames += 1;
                }
            }
            assert_eq!(frames, hz * 4);
            let queries = pipe.query_trace.unwrap();
            assert!(queries
                .iter()
                .any(|&(opcode, _)| opcode == 3 || opcode == 8));
            assert!(radii.windows(2).any(|pair| pair[0] != pair[1]));
            assert!(snapshots
                .windows(2)
                .any(|pair| pair[0].0[9] != pair[1].0[9]));
            (
                vm.tape.bytes().to_vec(),
                vm.tape.pointer(),
                pipe.output,
                queries,
                radii,
                snapshots,
            )
        };
        let reference = run(60, false);
        assert_eq!(reference, run(30, false));
        assert_eq!(reference, run(120, false));
        assert_eq!(run(30, true), run(60, true));
        assert_eq!(run(60, true), run(120, true));
    }

    #[test]
    #[ignore = "requires the Genesis BFN v3 lab"]
    fn contextual_mouse_routes_ads_and_guard_through_brainfuck() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&directory).join("genesis-ceiling-jump550.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut machine = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe::default();
        assert_eq!(
            machine.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, machine.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut actors = spatial_protocol::SpatialActors::default();
        let mut controls = controls::Controls::new(true);
        let mut bindings = bindings::Bindings::load("").unwrap();
        let mut pending = Vec::new();
        controls.focus(true, &mut pending);
        bindings.set_context_weapon(Some(0), &mut controls, &mut pending);
        bindings.event("mouse:right", true, &mut controls, &mut pending, true, true);
        let step = |machine: &mut vm::Vm,
                    pipe: &mut Pipe,
                    actors: &mut spatial_protocol::SpatialActors,
                    pending: &mut Vec<u8>| {
            pipe.input.extend(pending.drain(..));
            pipe.input.extend([128, 1]);
            assert_eq!(
                pump_native(machine, &program, pipe, &layout, actors).unwrap(),
                vm::Stop::WaitingForInput
            );
        };
        step(&mut machine, &mut pipe, &mut actors, &mut pending);
        assert!(actors.ads_visual > 0.0);
        assert_eq!(layout.snapshot(machine.tape.bytes()).unwrap().hud[3], 0);
        pending.extend([132, 32]);
        for _ in 0..23 {
            step(&mut machine, &mut pipe, &mut actors, &mut pending);
            let world = layout.snapshot(machine.tape.bytes()).unwrap();
            bindings.set_context_weapon(Some(world.hud[1]), &mut controls, &mut pending);
        }
        let world = layout.snapshot(machine.tape.bytes()).unwrap();
        assert_eq!((world.hud[1], world.hud[3], actors.ads_visual), (2, 1, 0.0));
        bindings.event(
            "mouse:right",
            false,
            &mut controls,
            &mut pending,
            true,
            true,
        );
        step(&mut machine, &mut pipe, &mut actors, &mut pending);
        assert_eq!(layout.snapshot(machine.tape.bytes()).unwrap().hud[3], 0);
    }

    #[test]
    #[ignore = "requires the generated Genesis low-ceiling lab"]
    fn genesis_low_ceiling_preserves_vertical_clearance() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source = fs::read(Path::new(&directory).join("genesis-low-ceiling.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let exercise = |packets: &[u8], release_at: Option<usize>| {
            let mut machine = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe::default();
            assert_eq!(
                machine.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, machine.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut actors = spatial_protocol::SpatialActors::default();
            pipe.input.extend(packets);
            let mut peak = 0;
            let mut folded_after_release = false;
            let mut slid = false;
            for tick in 1..=40 {
                if release_at == Some(tick) {
                    pipe.input.extend([137, 0]);
                }
                pipe.input.extend([128, 1]);
                assert_eq!(
                    pump_native(&mut machine, &program, &mut pipe, &layout, &mut actors).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let world = layout.snapshot(machine.tape.bytes()).unwrap();
                let crouched = world.spatial_eye() - world.vertical_position == 112;
                let body = if crouched { 144 } else { 256 };
                assert!(world.vertical_position + body <= 320);
                if release_at.is_some_and(|at| tick >= at)
                    && crouched
                    && world.vertical_position > 64
                {
                    folded_after_release = true;
                }
                slid |= actors.sliding;
                peak = peak.max(world.vertical_position);
                if tick == 40 {
                    assert_eq!(world.vertical_position, 0);
                    assert_eq!(world.vertical_velocity, 0);
                    if release_at.is_some() {
                        assert!(!crouched);
                    }
                }
            }
            (peak, folded_after_release, slid)
        };
        assert_eq!(exercise(&[132, 64], None), (64, false, false));
        assert_eq!(exercise(&[137, 2, 132, 64], Some(10)), (160, true, false));
        assert_eq!(
            exercise(&[137, 4, 129, 1, 128, 3, 137, 6, 128, 1, 132, 64], None),
            (160, false, true)
        );
    }

    #[test]
    #[ignore = "requires the generated Genesis range fixtures"]
    fn genesis_shotgun_damage_follows_the_authorized_distance_band() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        for (x, damage) in [(5, 3), (7, 2), (9, 1), (11, 0)] {
            let source =
                fs::read(Path::new(&directory).join(format!("genesis-shotgun-{x}.bf"))).unwrap();
            let program = compiler::compile(&source).unwrap();
            let mut vm = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe {
                query_trace: Some(Vec::new()),
                ..Pipe::default()
            };
            assert_eq!(
                vm.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut actors = spatial_protocol::SpatialActors::default();
            let hp = layout.snapshot(vm.tape.bytes()).unwrap().actors[0].hp;
            pipe.input
                .extend([129, 1, 128, 9, 129, 0, 132, 16, 128, 16]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors).unwrap(),
                vm::Stop::WaitingForInput
            );
            use crate::native_core::{CombatCore, EntityId, Hit, Input, RangeBand, Weapon};
            let before = layout.snapshot(vm.tape.bytes()).unwrap();
            let mut core = CombatCore::new(
                before.hud[0],
                Weapon::Shotgun,
                before.hud[9],
                before.hud[10],
                before.actors.map(|actor| actor.hp),
            )
            .unwrap();
            pipe.query_trace.as_mut().unwrap().clear();
            pipe.input.extend([132, 1, 128, 1]);
            assert_eq!(
                pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors).unwrap(),
                vm::Stop::WaitingForInput
            );
            let reply = pipe
                .query_trace
                .as_ref()
                .unwrap()
                .iter()
                .find(|(opcode, _)| *opcode == 3)
                .unwrap()
                .1;
            core.step(
                Input {
                    fire: true,
                    ..Input::default()
                },
                || {
                    let id = (reply & 15).checked_sub(1)?;
                    let band = match reply >> 4 {
                        0 => RangeBand::Near,
                        1 => RangeBand::Middle,
                        _ => RangeBand::Far,
                    };
                    Some(Hit {
                        target: EntityId(usize::from(id)),
                        band,
                    })
                },
                |_| {},
            );
            let world = layout.snapshot(vm.tape.bytes()).unwrap();
            assert_eq!(world.hud[1], 1);
            assert_eq!(core.snapshot().magazine, world.hud[9]);
            assert_eq!(core.target_health(EntityId(0)), Some(world.actors[0].hp));
            assert_eq!(hp - world.actors[0].hp, damage, "target tile {x}");
        }
    }

    #[test]
    #[ignore = "requires the three generated Genesis jump profiles"]
    fn genesis_profiles_preserve_height_and_land_on_the_exact_tick() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        for (ms, ticks) in [(450, 27), (550, 33), (650, 39)] {
            let source =
                fs::read(Path::new(&directory).join(format!("genesis-ceiling-jump{ms}.bf")))
                    .unwrap();
            let program = compiler::compile(&source).unwrap();
            let mut vm = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe::default();
            assert_eq!(
                vm.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut actors = spatial_protocol::SpatialActors::default();
            let mut samples = Vec::new();
            for tick in 1..=ticks + 1 {
                if tick == 1 || tick == ticks / 2 {
                    pipe.input.extend([132, 64]);
                }
                pipe.input.extend([128, 1]);
                assert_eq!(
                    pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let world = layout.snapshot(vm.tape.bytes()).unwrap();
                assert!(world.precise_vertical);
                assert_eq!(world.spatial_eye(), 192 + world.vertical_position);
                if tick < ticks {
                    let previous = samples.last().copied().unwrap_or(0);
                    assert_eq!(
                        world.vertical_velocity,
                        world.vertical_position as i16 - previous as i16
                    );
                }
                samples.push(world.vertical_position);
            }
            assert_eq!(samples.iter().max(), Some(&160), "{ms} ms");
            assert!(
                samples[..ticks - 1].iter().all(|&height| height > 0),
                "{ms} ms"
            );
            assert_eq!(&samples[ticks - 1..], &[0, 0], "{ms} ms");
            assert!(samples
                .windows(2)
                .all(|pair| pair[0].abs_diff(pair[1]) <= 24));
            assert!(samples.iter().any(|height| height % 16 != 0));
        }
    }

    #[test]
    #[ignore = "requires the generated Nightfall rifle lab"]
    fn rifle_lab_cadence_recoil_and_partial_reload() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source =
            fs::read(Path::new(&directory).join("kinetic-nightfall-rifle-lab.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe::default();
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut actors = spatial_protocol::SpatialActors::default();
        let mut run = |packets: &[u8]| {
            for packet in packets.chunks(2) {
                pipe.input.extend(packet);
                assert_eq!(
                    pump_native(&mut vm, &program, &mut pipe, &layout, &mut actors).unwrap(),
                    vm::Stop::WaitingForInput
                );
            }
            let world = layout.snapshot(vm.tape.bytes()).unwrap();
            (
                [world.hud[1], world.hud[9], world.hud[10]],
                actors.rifle_recoil(),
            )
        };
        assert_eq!(run(&[132, 128, 128, 16]).0, [3, 30, 60]);
        let (first, initial_kick) = run(&[131, 1, 128, 1]);
        assert_eq!(first, [3, 29, 60]);
        assert_eq!(run(&[128, 5]).0, [3, 29, 60]);
        let (second, burst_kick) = run(&[128, 1]);
        assert_eq!(second, [3, 28, 60]);
        assert!(burst_kick > initial_kick);
        assert_eq!(run(&[131, 0, 132, 2, 128, 14]).1, 0.0);
        assert_eq!(run(&[128, 41]).0, [3, 30, 58]);
        run(&[131, 1]);
        for _ in 0..30 {
            run(&[128, 6]);
        }
        assert_eq!(run(&[128, 40]), ([3, 0, 58], 0.0));
        run(&[131, 0, 132, 2]);
        for _ in 0..13 {
            run(&[128, 4]);
        }
        assert_eq!(run(&[128, 3]).0, [3, 30, 28]);
    }

    #[test]
    fn spatial_round_trip_resumes_brainfuck_with_the_authorized_reply() {
        let mut source = Vec::new();
        for byte in b"BFS\x01\x01\x01\x20\x00\x00\x00" {
            source.extend_from_slice(b"[-]");
            source.extend(std::iter::repeat_n(b'+', usize::from(*byte)));
            source.push(b'.');
        }
        source.extend_from_slice(b",.");
        let program = compiler::compile(&source).unwrap();
        let mut machine = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe::default();
        assert_eq!(
            machine.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let request = spatial_protocol::Request::decode(&pipe.output).unwrap();
        let mut bodies = [Some(spatial::Body {
            center: spatial::Point { x: 240, y: 128 },
            half_width: 24,
            height: 192,
        })];
        let reply = spatial_protocol::dispatch(request, &mut bodies, |_, _| false, []).unwrap();
        pipe.output.clear();
        pipe.input.push_back(reply);
        assert_eq!(
            machine.run(&program, &mut pipe).unwrap(),
            vm::Stop::Finished
        );
        assert_eq!(pipe.output, [1]);
        assert_eq!(bodies[0].unwrap().center.x, 272);
    }

    #[test]
    #[ignore = "requires the generated Kinetic spatial-preview campaign"]
    fn sprint_to_fire_waits_for_simulation_recovery() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let source =
            fs::read(Path::new(&directory).join("kinetic-spatial-continuous-campaign.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let mut vm = vm::Vm::new(30_000).unwrap();
        let mut pipe = Pipe::default();
        assert_eq!(
            vm.run(&program, &mut pipe).unwrap(),
            vm::Stop::WaitingForInput
        );
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
        pipe.output.clear();
        let mut actors = spatial_protocol::SpatialActors::default();
        let mut run = |bytes: &[u8]| {
            pipe.input.extend(bytes);
            let mut queries = 0;
            loop {
                assert_eq!(
                    vm.run(&program, &mut pipe).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let world = layout.snapshot(vm.tape.bytes()).unwrap();
                if !spatial_protocol::is_host_request(&pipe.output) {
                    return (
                        world.x,
                        world.hud[9],
                        queries,
                        actors.sliding,
                        actors.ads_visual,
                    );
                }
                if pipe.output == spatial_protocol::FIREARM_QUERY {
                    queries += 1;
                }
                let reply = actors.service(&pipe.output, &world);
                pipe.output.clear();
                pipe.input.push_front(reply);
            }
        };
        let (start, mag, _, _, _) = run(&[]);
        let (sprinted, after, queries, _, _) = run(&[137, 4, 129, 1, 131, 1, 128, 4]);
        assert!(sprinted - start > 4);
        assert_eq!((after, queries), (mag, 0));
        assert_eq!((run(&[137, 0, 129, 0, 128, 9]).1), mag);
        assert_eq!(run(&[128, 1]).1, mag - 1);
        let (before_slide, _, _, _, _) = run(&[131, 0, 137, 4, 129, 1, 128, 2]);
        let (slid, _, _, sliding, _) = run(&[137, 6, 128, 3]);
        assert!(sliding && slid - before_slide > 3);
        assert!(!run(&[129, 0, 128, 13]).3);
        let (_, _, _, _, ads) = run(&[137, 8, 128, 20]);
        assert_eq!(ads, 1.0);
        let (before, _, _, _, _) = run(&[]);
        let (after, _, _, _, _) = run(&[129, 1, 128, 6]);
        assert!((3..=5).contains(&(after - before)));
        assert_eq!(run(&[137, 12, 128, 7]).4, 0.0);
    }

    #[test]
    #[ignore = "requires the generated Kinetic spatial-preview campaign"]
    fn kinetic_spatial_campaign_replay_is_deterministic() {
        let directory = std::env::var_os("BFENGINE_NATIVE_FIXTURES").unwrap();
        let directory = Path::new(&directory);
        let source = fs::read(directory.join("kinetic-spatial-continuous-campaign.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        let run = |hz: u16, victory, layered_viewmodel| {
            let name = if victory {
                "victory.input"
            } else {
                "defeat.input"
            };
            let replay = fs::read(directory.join(name)).unwrap();
            let mut vm = vm::Vm::new(30_000).unwrap();
            let mut pipe = Pipe::default();
            assert_eq!(
                vm.run(&program, &mut pipe).unwrap(),
                vm::Stop::WaitingForInput
            );
            let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
            pipe.output.clear();
            let mut renderer = native::Renderer::default();
            let lens = native::Lens::new((160, 100), 160, 90.0).unwrap();
            let opts = hybrid::Options {
                minimap: false,
                effects: false,
                monochrome: false,
            };
            let mut pixels = Vec::new();
            let mut actors = spatial_protocol::SpatialActors::default();
            let mut replies = Vec::new();
            let mut poses = Vec::new();
            // Fire once before the defeat recording so it exercises the geometry service.
            let initial = if victory {
                &[][..]
            } else {
                &[132, 1, 128, 1][..]
            };
            let replay = initial.iter().chain(&replay).copied();
            let mut last_tick = 0u16;
            for byte in replay {
                pipe.input.push_back(byte);
                loop {
                    if vm.run(&program, &mut pipe).unwrap() == vm::Stop::Finished {
                        let expected = if victory {
                            b"VICTORY\n".as_slice()
                        } else {
                            b"DEFEAT\n"
                        };
                        assert!(pipe.output.ends_with(expected), "{:?}", pipe.output);
                        assert!(!replies.is_empty());
                        return (
                            pipe.output,
                            vm.tape.bytes().to_vec(),
                            vm.tape.pointer(),
                            replies,
                            poses,
                        );
                    }
                    if !spatial_protocol::is_host_request(&pipe.output) {
                        break;
                    }
                    let world = layout.snapshot(vm.tape.bytes()).unwrap();
                    let reply = actors.service(&pipe.output, &world);
                    if pipe.output == spatial_protocol::FIREARM_QUERY {
                        replies.push(reply);
                    } else {
                        poses.push(actors.positions(&world));
                    }
                    pipe.output.clear();
                    pipe.input.push_front(reply);
                }
                let world = layout.snapshot(vm.tape.bytes()).unwrap();
                let previous = u32::from(last_tick) * u32::from(hz) / 60;
                let current = u32::from(world.tick) * u32::from(hz) / 60;
                last_tick = world.tick;
                // Replay packets can advance several simulation ticks at once.
                // Present at the sampled state when at least one slot elapsed.
                for _ in 0..current.saturating_sub(previous).min(2) {
                    renderer.draw_with_pose(
                        &world,
                        lens,
                        opts,
                        &mut pixels,
                        |_| None,
                        native::RenderPose {
                            origin: (f64::from(world.x) / 16.0, f64::from(world.y) / 16.0),
                            eye_subunits: world.eye_subunits(),
                            enemies: actors.positions(&world),
                            hitboxes: false,
                            kinetic_weapon: Some(native::WeaponPose {
                                sprint: actors.sprint_visual,
                                sliding: actors.sliding,
                                layered_viewmodel,
                                ..native::WeaponPose::default()
                            }),
                        },
                    );
                }
            }
            panic!("replay did not finish");
        };
        for victory in [false, true] {
            let frequent = run(60, victory, false);
            assert!(frequent.4.len() > 1);
            assert!(
                frequent.4.iter().flatten().any(|&(x, y)| {
                    (x.fract() != 0.5 || y.fract() != 0.5) && x >= 1.0 && y >= 1.0
                }),
                "expected an actor to move off the middle of its tile"
            );
            for (hz, layered) in [(30, false), (120, false), (60, true)] {
                assert_eq!(frequent, run(hz, victory, layered));
            }
        }
    }

    #[test]
    fn campaign_endings_and_tape_agree_at_different_render_schedules() {
        let directory =
            std::env::var_os("BFENGINE_NATIVE_FIXTURES").expect("set BFENGINE_NATIVE_FIXTURES");
        let directory = Path::new(&directory);
        let source = fs::read(directory.join("native-evolution-campaign.bf")).unwrap();
        let program = compiler::compile(&source).unwrap();
        for (name, ending) in [
            ("victory.input", b"VICTORY\n".as_slice()),
            ("defeat.input", b"DEFEAT\n".as_slice()),
        ] {
            let replay = fs::read(directory.join(name)).unwrap();
            let run = |cadence| {
                let mut vm = vm::Vm::new(30_000).unwrap();
                let mut pipe = Pipe::default();
                assert_eq!(
                    vm.run(&program, &mut pipe).unwrap(),
                    vm::Stop::WaitingForInput
                );
                let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes()).unwrap();
                pipe.output.clear();
                let lens = native::Lens::new((160, 100), 160, 90.0).unwrap();
                let mut renderer = native::Renderer::default();
                let mut pixels = Vec::new();
                let opts = hybrid::Options {
                    minimap: false,
                    effects: false,
                    monochrome: false,
                };
                let mut camera = native::PlanarCamera::default();
                let mut stance = native::StanceCamera::default();
                let mut enemies = native::EnemyMotion::default();
                let start = Instant::now();
                let mut cursor = 0;
                let mut packets = 0;
                while cursor < replay.len() {
                    let length = match replay[cursor] {
                        130 => 3,
                        128 | 129 | 131 | 132 | 135 | 136 | 137 | 138 => 2,
                        _ => 1,
                    };
                    pipe.input.extend(&replay[cursor..cursor + length]);
                    cursor += length;
                    if vm.run(&program, &mut pipe).unwrap() == vm::Stop::Finished {
                        break;
                    }
                    let world = layout.snapshot(vm.tape.bytes()).unwrap();
                    let stamp = start + std::time::Duration::from_millis(packets * 8);
                    camera.observe(&world, stamp);
                    enemies.observe(&world, stamp);
                    if packets % cadence == 0 {
                        renderer.draw_with_pose(
                            &world,
                            lens,
                            opts,
                            &mut pixels,
                            |_| None,
                            native::RenderPose {
                                origin: camera.origin(&world, stamp),
                                eye_subunits: stance.eye(&world, stamp),
                                enemies: enemies.positions(stamp),
                                hitboxes: false,
                                kinetic_weapon: None,
                            },
                        );
                    }
                    packets += 1;
                }
                assert!(pipe.output.ends_with(ending), "{name}");
                (pipe.output, vm.tape.bytes().to_vec(), vm.tape.pointer())
            };
            assert_eq!(run(1), run(7));
        }
    }
}
