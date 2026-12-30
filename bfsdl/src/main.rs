#![deny(unsafe_code)]

use bfsdl::bindings::Bindings;
use bfsdl::interface::{self, Action, Effect, Navigation};
use bfsdl::pacing::{FramePacer, NativeFps};
use bfsdl::{bridge, controls::Controls, frame, hybrid, native, spatial_protocol};
use bfvm::{
    compiler::compile,
    io::{Device, Input},
    live::Clock,
    vm::{Stop, Vm},
};
use font8x8::{UnicodeFonts, BASIC_FONTS};
use sdl3::{
    event::{Event, WindowEvent},
    keyboard::Keycode,
    mouse::MouseButton,
    pixels::{Color, PixelFormat},
    render::{create_renderer, FRect, ScaleMode, Texture, WindowCanvas},
};
use std::{
    collections::VecDeque,
    error::Error,
    fs, io,
    path::PathBuf,
    thread,
    time::{Duration, Instant},
};

#[path = "native_preview.rs"]
mod native_preview;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Default)]
struct Args {
    source: Option<PathBuf>,
    native_core_preview: bool,
    industrial_preview: bool,
    gpu_preview: bool,
    gpu_exploration: bool,
    environmental_preview: Option<PathBuf>,
    gpu_arsenal: bool,
    arsenal_ascension: bool,
    combat_vfx: bool,
    hostility_ascension: bool,
    combat_identity: bool,
    enemy_material_study: bool,
    compiler_visual_study: bool,
    compiler_combat_lab: bool,
    enemy_material_reference: bool,
    health_config: Option<PathBuf>,
    environment_config: Option<PathBuf>,
    identity_config: Option<PathBuf>,
    dump_effective_config: bool,
    gpu_timing: bool,
    ballistic_study: bool,
    ballistic_combat_lab: bool,
    ballistic_mp5: bool,
    ballistic_compiler: bool,
    ballistic_armed: bool,
    ballistic_config: Option<std::path::PathBuf>,
    enemy_config: Option<PathBuf>,
    graphics_config: Option<PathBuf>,
    anatomical_preview: bool,
    bindings: Option<PathBuf>,
    movement_config: Option<PathBuf>,
    extended_knife: bool,
    hostility_preview: bool,
    gunplay_preview: bool,
    combat_intelligence_preview: bool,
    layered_viewmodel: bool,
    mouse_off: bool,
    combat_input: bool,
    monochrome: bool,
    fullscreen: bool,
    seconds: Option<u64>,
    hybrid: bool,
    size: Option<(usize, usize)>,
    sensitivity_x: Option<f32>,
    sensitivity_y: Option<f32>,
    invert_y: bool,
    reduced_effects: bool,
    weapon_vibration: Option<f64>,
    capture_frame: Option<PathBuf>,
    native: bool,
    fov: Option<f64>,
    rays: Option<usize>,
    fps: Option<NativeFps>,
}

fn options() -> Result<Option<Args>> {
    let mut args = Args::default();
    let mut raw = std::env::args_os().skip(1);
    while let Some(value) = raw.next() {
        match value.to_str() {
            Some("--help" | "-h") => {
                println!(
                    "usage: ArithmeticWarfare [--bindings FILE] [--movement-config FILE] [--industrial-preview] [--gpu-preview | --gpu-exploration] [--gpu-arsenal] [--arsenal-ascension-preview] [--combat-vfx-preview] [--hostility-ascension-preview] [--combat-identity-preview] [--enemy-material-study] [--compiler-visual-study | --compiler-combat-lab] [--enemy-material-reference] [--health-config FILE] [--environment-config FILE] [--identity-config FILE] [--dump-effective-config] [--gpu-timing] [--ballistic-study | --ballistic-combat-lab [--ballistic-mp5] [--ballistic-compiler | --ballistic-armed]] [--ballistic-config FILE] [--enemy-config FILE] [--graphics-config FILE] [--anatomical-preview] [--extended-knife] [--hostility-preview] [--gunplay-preview] [--combat-intelligence-preview] [--layered-viewmodel] [--combat-input] [--hybrid | --native | --native-core-preview] [--resolution 160x100|240x150|320x200|640x360|960x540|1280x720] [--fov N] [--rays N] [--fps 30|60|120] [--sensitivity-x N] [--sensitivity-y N] [--invert-y] [--reduced-effects] [--weapon-vibration 0..1] [--no-mouse] [--mono] [--fullscreen] [--seconds N] SOURCE"
                );
                println!("Environmental inspection: --environmental-preview FILE.obj [--gpu-timing]");
                return Ok(None);
            }
            Some("--movement-config") => {
                args.movement_config = Some(
                    raw.next()
                        .ok_or("--movement-config requires a file")?
                        .into(),
                );
            }
            Some("--bindings") => {
                args.bindings = Some(raw.next().ok_or("--bindings requires a file")?.into())
            }
            Some("--anatomical-preview") => args.anatomical_preview = true,
            Some("--gpu-preview") => args.gpu_preview = true,
            Some("--environmental-preview") => {
                args.environmental_preview = Some(
                    raw.next()
                        .ok_or("--environmental-preview requires an OBJ path")?
                        .into(),
                );
            }
            Some("--compiler-combat-lab") => args.compiler_combat_lab = true,
            Some("--compiler-visual-study") => args.compiler_visual_study = true,
            Some("--enemy-material-study") => args.enemy_material_study = true,
            Some("--enemy-material-reference") => args.enemy_material_reference = true,
            Some("--combat-identity-preview") => args.combat_identity = true,
            Some("--enemy-config") => {
                args.enemy_config = Some(raw.next().ok_or("--enemy-config requires a file")?.into())
            }
            Some("--ballistic-combat-lab") => args.ballistic_combat_lab = true,
            Some("--ballistic-armed") => args.ballistic_armed = true,
            Some("--ballistic-compiler") => args.ballistic_compiler = true,
            Some("--ballistic-mp5") => args.ballistic_mp5 = true,
            Some("--ballistic-study") => args.ballistic_study = true,
            Some("--ballistic-config") => {
                args.ballistic_config = Some(
                    raw.next()
                        .ok_or("--ballistic-config requires a file")?
                        .into(),
                );
            }
            Some("--gpu-timing") => args.gpu_timing = true,
            Some("--dump-effective-config") => args.dump_effective_config = true,
            Some("--identity-config") => {
                args.identity_config = Some(
                    raw.next()
                        .ok_or("--identity-config requiere un TOML")?
                        .into(),
                )
            }
            Some("--environment-config") => {
                args.environment_config = Some(
                    raw.next()
                        .ok_or("--environment-config requiere un TOML")?
                        .into(),
                );
            }
            Some("--health-config") => {
                args.health_config =
                    Some(raw.next().ok_or("--health-config requires a file")?.into())
            }
            Some("--hostility-ascension-preview") => args.hostility_ascension = true,
            Some("--combat-vfx-preview") => args.combat_vfx = true,
            Some("--graphics-config") => {
                args.graphics_config = Some(
                    raw.next()
                        .ok_or("--graphics-config requires a TOML file")?
                        .into(),
                );
            }
            Some("--arsenal-ascension-preview") => args.arsenal_ascension = true,
            Some("--gpu-arsenal") => args.gpu_arsenal = true,
            Some("--gpu-exploration") => args.gpu_exploration = true,
            Some("--industrial-preview") => args.industrial_preview = true,
            Some("--layered-viewmodel") => args.layered_viewmodel = true,
            Some("--hostility-preview") => args.hostility_preview = true,
            Some("--extended-knife") => args.extended_knife = true,
            Some("--combat-intelligence-preview") => args.combat_intelligence_preview = true,
            Some("--gunplay-preview") => args.gunplay_preview = true,
            Some("--no-mouse") => args.mouse_off = true,
            Some("--combat-input") => args.combat_input = true,
            Some("--hybrid") => args.hybrid = true,
            Some("--native") => args.native = true,
            Some("--native-core-preview") => {
                args.native_core_preview = true;
                args.native = true;
            }
            Some("--fov") => {
                args.fov = Some(
                    raw.next()
                        .and_then(|v| v.to_str()?.parse().ok())
                        .ok_or("--fov requires an angle in degrees")?,
                );
            }
            Some("--fps") => {
                args.fps = Some(NativeFps::parse(
                    raw.next().as_deref().and_then(|value| value.to_str()),
                )?);
            }
            Some("--rays") => {
                args.rays = Some(
                    raw.next()
                        .and_then(|v| v.to_str()?.parse().ok())
                        .ok_or("--rays requires a positive count")?,
                );
            }
            Some("--resolution") => {
                args.size = Some(match raw.next().as_deref().and_then(|v| v.to_str()) {
                    Some("160x100") => (160, 100),
                    Some("240x150") => (240, 150),
                    Some("320x200") => (320, 200),
                    Some("640x360") => (640, 360),
                    Some("960x540") => (960, 540),
                    Some("1280x720") => (1280, 720),
                    _ => return Err("unsupported resolution".into()),
                });
            }
            Some(axis @ ("--sensitivity-x" | "--sensitivity-y")) => {
                let value = raw
                    .next()
                    .and_then(|n| n.to_str()?.parse::<f32>().ok())
                    .filter(|n| n.is_finite() && (0.001..=10.0).contains(n))
                    .ok_or("mouse sensitivity must be between 0.001 and 10")?;
                if axis == "--sensitivity-x" {
                    args.sensitivity_x = Some(value);
                } else {
                    args.sensitivity_y = Some(value);
                }
            }
            Some("--invert-y") => args.invert_y = true,
            Some("--reduced-effects") => args.reduced_effects = true,
            Some("--weapon-vibration") => {
                args.weapon_vibration = Some(
                    raw.next()
                        .and_then(|value| value.to_str()?.parse::<f64>().ok())
                        .filter(|value| (0.0..=1.0).contains(value))
                        .ok_or("--weapon-vibration requires a number from 0 to 1")?,
                );
            }

            Some("--capture-frame") => {
                args.capture_frame = Some(
                    raw.next()
                        .ok_or("--capture-frame requires a BMP path")?
                        .into(),
                );
            }
            Some("--mono") => args.monochrome = true,
            Some("--fullscreen") => args.fullscreen = true,
            Some("--seconds") => {
                let duration = raw
                    .next()
                    .and_then(|n| n.to_str()?.parse::<u64>().ok())
                    .filter(|n| *n > 0)
                    .ok_or("--seconds requires a positive integer")?;
                args.seconds = Some(duration);
            }
            Some(option) if option.starts_with('-') => {
                return Err(format!("unknown option {option}").into());
            }
            _ if args.source.is_none() => args.source = Some(value.into()),
            _ => return Err("expected one Brainfuck artifact".into()),
        }
    }
    if args.ballistic_config.is_some() && !args.ballistic_study && !args.ballistic_combat_lab {
        return Err("--ballistic-config requires a ballistic study or lab".into());
    }
    if (args.ballistic_mp5 || args.ballistic_compiler || args.ballistic_armed)
        && !args.ballistic_combat_lab
    {
        return Err("ballistic variants require --ballistic-combat-lab".into());
    }
    if args.ballistic_combat_lab {
        if (args.ballistic_armed && args.ballistic_compiler)
            || args.ballistic_study
            || args.compiler_combat_lab
            || args.gpu_exploration
            || args.enemy_material_study
            || args.compiler_visual_study
            || args.arsenal_ascension
        {
            return Err("--ballistic-combat-lab requires a dedicated session".into());
        }
        args.native = true;
        args.native_core_preview = true;
        args.combat_identity = true;
    }
    if args.ballistic_study && args.source.is_some() {
        return Err("--ballistic-study uses an embedded synthetic target track".into());
    }
    if args.dump_effective_config {
        args.native_core_preview = true;
        args.combat_identity = true;
    }
    if args.compiler_combat_lab {
        if args.gpu_exploration
            || args.enemy_material_study
            || args.compiler_visual_study
            || args.arsenal_ascension
        {
            return Err("--compiler-combat-lab requiere una sesión de combate".into());
        }
        args.native_core_preview = true;
        args.native = true;
        args.combat_identity = true;
    }
    if args.environmental_preview.is_some() {
        if args.source.is_some()
            || args.gpu_arsenal
            || args.arsenal_ascension
            || args.combat_vfx
            || args.hostility_ascension
            || args.combat_identity
            || args.compiler_visual_study
            || args.enemy_material_study
            || args.ballistic_study
        {
            return Err("--environmental-preview requires a dedicated inspection session".into());
        }
        args.native = true;
        args.native_core_preview = true;
        args.gpu_exploration = true;
    }
    if args.size == Some((1280, 720)) && !args.native_core_preview {
        return Err("1280x720 requires --native-core-preview".into());
    }
    args.enemy_material_study |= args.compiler_visual_study;
    if args.enemy_material_reference && !args.enemy_material_study {
        return Err("--enemy-material-reference requiere --enemy-material-study".into());
    }
    if args.enemy_material_study {
        args.combat_identity = true;
        args.gpu_exploration = true;
    }
    if args.enemy_config.is_some() && !args.combat_identity {
        return Err("--enemy-config requires --combat-identity-preview".into());
    }
    if args.health_config.is_some() && !args.combat_identity {
        return Err("--health-config requires --combat-identity-preview".into());
    }
    if args.identity_config.is_some() && !args.combat_identity {
        return Err("--identity-config requiere Combat Identity".into());
    }
    if args.environment_config.is_some() && !args.combat_identity {
        return Err("--environment-config requiere el laboratorio GPU Combat Identity".into());
    }
    args.hostility_ascension |= args.combat_identity;
    args.combat_vfx |= args.hostility_ascension;
    if args.graphics_config.is_some() && !args.combat_vfx {
        return Err("--graphics-config requires --combat-vfx-preview".into());
    }
    args.gpu_exploration |= args.arsenal_ascension;
    args.arsenal_ascension |= args.combat_vfx;
    args.gpu_preview |= args.combat_vfx;
    args.gpu_preview |= args.gpu_exploration;
    args.gpu_arsenal |= args.arsenal_ascension;
    if args.gpu_timing && !args.gpu_preview {
        return Err("--gpu-timing requires an SDL GPU profile".into());
    }
    if args.gpu_arsenal && !args.gpu_preview {
        return Err("--gpu-arsenal requires --gpu-preview or --gpu-exploration".into());
    }
    if args.gpu_preview
        && (!args.native_core_preview
            || args.anatomical_preview
            || args.layered_viewmodel
            || args.fullscreen
            || args.capture_frame.is_some()
            || args.rays.is_some())
    {
        return Err("--gpu-preview requires --native-core-preview and a fixed window; anatomy, layered viewmodel, fullscreen, capture and rays are unavailable".into());
    }
    if args.anatomical_preview && (!args.native_core_preview || args.layered_viewmodel) {
        return Err(
            "--anatomical-preview requires --native-core-preview and the 3D viewmodel".into(),
        );
    }
    if args.industrial_preview && !args.native_core_preview {
        return Err("--industrial-preview requires --native-core-preview".into());
    }
    if args.movement_config.is_some() && !args.native_core_preview {
        return Err("--movement-config requires --native-core-preview".into());
    }
    if args.native_core_preview && (args.source.is_some() || args.extended_knife) {
        return Err(
            "--native-core-preview uses embedded Gunplay Lab and the standard knife profile".into(),
        );
    }
    if args.hostility_preview && !args.native {
        return Err("--hostility-preview requires --native".into());
    }
    if args.gunplay_preview && !args.native {
        return Err("--gunplay-preview requires --native".into());
    }
    if args.native && args.hybrid {
        return Err("choose either --native or --hybrid".into());
    }
    if !args.native && args.fps.is_some() {
        return Err("--fps requires --native".into());
    }
    if !args.native
        && (args.fov.is_some()
            || args.rays.is_some()
            || matches!(args.size, Some((640, 360) | (960, 540))))
    {
        return Err("--fov, --rays, 640x360 and 960x540 require --native".into());
    }
    Ok(Some(args))
}

// Shared fixed input tape for the bounded SDL dummy validation.
fn validation_script(args: &Args) -> bool {
    args.seconds.is_some()
        && args.mouse_off
        && std::env::var("SDL_VIDEODRIVER").as_deref() == Ok("dummy")
        && std::env::var("AW_SDL_VALIDATION").as_deref() == Ok("1")
}

fn validation_input(tick: u64) -> &'static [u8] {
    match tick {
        0 => &[130, 237, 255, 137, 2],
        2 => &[131, 1],
        62 => &[131, 0, 130, 19, 0, 137, 4, 129, 1],
        99 => &[137, 0, 132, 2],
        155 => &[132, 16],
        174 => &[131, 1],
        205 => &[131, 0, 129, 0],
        210 => &[132, 4],
        220 => &[129, 1],
        237 => &[129, 0, 131, 1],
        247 => &[131, 0, 132, 2],
        _ => &[],
    }
}

#[derive(Default)]
struct Pipe {
    bytes: VecDeque<u8>,
    output: Vec<u8>,
    first_output: Option<Instant>,
}

impl Device for Pipe {
    fn input(&mut self) -> io::Result<Input> {
        if spatial_protocol::is_host_request(&self.output) {
            return Ok(Input::Pending);
        }
        Ok(self.bytes.pop_front().map_or(Input::Pending, Input::Byte))
    }
    fn output(&mut self, byte: u8) -> io::Result<()> {
        if self.output.len() >= 64 * 1024 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unframed output exceeds 64 KiB",
            ));
        }
        if self.output.is_empty() {
            self.first_output = Some(Instant::now());
        }
        self.output.push(byte);
        Ok(())
    }
}

struct Display {
    canvas: WindowCanvas,
    mouse: sdl3::mouse::MouseUtil,
    captured: bool,
}

impl Display {
    fn draw_pixels(
        &mut self,
        texture: &mut Texture<'_>,
        pixels: &[u8],
        size: (usize, usize),
        capture: Option<&std::path::Path>,
    ) -> Result<Option<(Duration, Duration)>> {
        let Some((x, y, w, h)) = hybrid::fit(size, self.canvas.output_size()?) else {
            return Ok(None);
        };
        let started = Instant::now();
        texture.update(None, pixels, size.0 * 3)?;
        let upload = started.elapsed();
        self.canvas.set_draw_color(Color::BLACK);
        self.canvas.clear();
        self.canvas.copy(texture, None, FRect::new(x, y, w, h))?;
        if let Some(path) = capture {
            self.canvas.read_pixels(None)?.save_bmp(path)?;
        }
        let started = Instant::now();
        if !self.canvas.present() {
            return Err(sdl3::get_error().into());
        }
        Ok(Some((upload, started.elapsed())))
    }
    fn capture(&mut self, desired: bool) {
        if desired != self.captured {
            self.mouse
                .set_relative_mouse_mode(self.canvas.window(), desired);
            self.captured = self.mouse.relative_mouse_mode(self.canvas.window());
            if desired && !self.captured {
                eprintln!("SDL relative capture unavailable: {}", sdl3::get_error());
            }
        }
    }

    fn draw(&mut self, rows: &[Vec<frame::Cell>]) -> Result<bool> {
        self.draw_menu_frame(rows, None)
    }

    fn draw_menu_frame(
        &mut self,
        rows: &[Vec<frame::Cell>],
        capture: Option<&std::path::Path>,
    ) -> Result<bool> {
        const PALETTE: [(u8, u8, u8); 16] = [
            (0, 0, 0),
            (205, 49, 49),
            (13, 188, 121),
            (229, 229, 16),
            (36, 114, 200),
            (188, 63, 188),
            (17, 168, 205),
            (229, 229, 229),
            (102, 102, 102),
            (241, 76, 76),
            (35, 209, 139),
            (245, 245, 67),
            (59, 142, 234),
            (214, 112, 214),
            (41, 184, 219),
            (255, 255, 255),
        ];
        let Some(frame::FrameFit { scale, left, top }) =
            frame::fit(rows, self.canvas.output_size()?)
        else {
            return Ok(false);
        };
        let mut pixels: [Vec<FRect>; 16] = std::array::from_fn(|_| Vec::new());
        for (row, cells) in rows.iter().enumerate() {
            for (column, cell) in cells.iter().enumerate() {
                let Some(glyph) = BASIC_FONTS.get(char::from(cell.byte)) else {
                    continue;
                };
                for (y, bits) in glyph.into_iter().enumerate() {
                    for x in 0..8 {
                        if bits & (1 << x) != 0 {
                            pixels[cell.ink].push(FRect::new(
                                left + (column * 8 + x) as f32 * scale,
                                top + (row * 9 + y) as f32 * scale,
                                scale,
                                scale,
                            ));
                        }
                    }
                }
            }
        }
        self.canvas.set_draw_color(Color::BLACK);
        self.canvas.clear();
        for ((r, g, b), batch) in PALETTE.into_iter().zip(pixels) {
            if !batch.is_empty() {
                self.canvas.set_draw_color(Color::RGB(r, g, b));
                self.canvas.fill_rects(&batch)?;
            }
        }
        if let Some(path) = capture {
            self.canvas.read_pixels(None)?.save_bmp(path)?;
        }
        if !self.canvas.present() {
            return Err(sdl3::get_error().into());
        }
        Ok(true)
    }
}

impl Drop for Display {
    fn drop(&mut self) {
        self.capture(false);
    }
}

fn mouse_binding(button: MouseButton) -> Option<&'static str> {
    match button {
        MouseButton::Left => Some("mouse:left"),
        MouseButton::Right => Some("mouse:right"),
        MouseButton::Middle => Some("mouse:middle"),
        _ => None,
    }
}

#[derive(Default)]
struct Samples {
    times: VecDeque<u128>,
    max: u128,
}

impl Samples {
    fn push(&mut self, time: Duration) {
        let ns = time.as_nanos();
        self.max = self.max.max(ns);
        if self.times.len() == 4096 {
            self.times.pop_front();
        }
        self.times.push_back(ns);
    }
    fn report(self, label: &str) {
        let mut data = Vec::from(self.times);
        data.sort_unstable();
        if !data.is_empty() {
            let mean = data.iter().map(|&ns| ns as f64).sum::<f64>() / data.len() as f64;
            let deviation = (data
                .iter()
                .map(|&ns| (ns as f64 - mean).powi(2))
                .sum::<f64>()
                / data.len() as f64)
                .sqrt();
            eprintln!(
                "{label}_mean_ns={mean:.0} {label}_stddev_ns={deviation:.0} {label}_samples={} {label}_median_ns={} {label}_p95_ns={} {label}_p99_ns={} {label}_max_ns={}",
                data.len(),
                data[data.len() / 2],
                data[(data.len() * 95).div_ceil(100) - 1],
                data[(data.len() * 99).div_ceil(100) - 1],
                self.max
            );
        }
    }
}

fn menu(
    display: &mut Display,
    events: &mut sdl3::EventPump,
    nav: &mut Navigation,
    message: &str,
) -> Result<Effect> {
    display.capture(false);
    let mut pressed = None;
    let mut dirty = true;
    loop {
        let rows = interface::menu_rows(nav, message, pressed);
        if dirty {
            display.draw(&rows)?;
        }
        dirty = false;
        let window = display.canvas.window().size();
        for event in events.poll_iter().take(256) {
            let effect = match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: WindowEvent::CloseRequested,
                    ..
                } => {
                    return Ok(Effect::Exit);
                }
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => {
                    pressed = None;
                    Effect::None
                }
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => {
                    pressed = None;
                    match key {
                        Keycode::Up => {
                            nav.move_focus(-1);
                            Effect::None
                        }
                        Keycode::Down => {
                            nav.move_focus(1);
                            Effect::None
                        }
                        Keycode::Return | Keycode::Space => nav.activate(),
                        Keycode::Escape if nav.screen() == interface::Screen::Main => {
                            return Ok(Effect::Exit);
                        }
                        Keycode::Escape => nav.dispatch(Action::Back),
                        _ => Effect::None,
                    }
                }
                Event::MouseMotion { x, y, .. } => {
                    if let Some(row) = interface::menu_hit(&rows, nav.screen(), window, (x, y)) {
                        nav.hover(row);
                    }
                    Effect::None
                }
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    x,
                    y,
                    ..
                } => {
                    pressed = interface::menu_hit(&rows, nav.screen(), window, (x, y));
                    Effect::None
                }
                Event::MouseButtonUp {
                    mouse_btn: MouseButton::Left,
                    x,
                    y,
                    ..
                } => {
                    let row = interface::menu_hit(&rows, nav.screen(), window, (x, y));
                    match pressed
                        .take()
                        .filter(|&pressed_row| row == Some(pressed_row))
                    {
                        Some(row) => nav.select_row(row),
                        None => Effect::None,
                    }
                }
                _ => Effect::None,
            };
            if effect != Effect::None {
                return Ok(effect);
            }
            dirty = true;
        }
        thread::sleep(Duration::from_millis(12));
    }
}

fn load_bindings(path: Option<&std::path::Path>) -> Result<Bindings> {
    let binding_text = path
        .map(fs::read_to_string)
        .transpose()?
        .unwrap_or_default();
    let bindings = Bindings::load(&binding_text)?;
    if path.is_some() {
        bindings.validate_sources(|name| {
            Keycode::from_name(name).is_some_and(|key| {
                !matches!(
                    key,
                    Keycode::X
                        | Keycode::Escape
                        | Keycode::M
                        | Keycode::F6
                        | Keycode::F7
                        | Keycode::F8
                        | Keycode::F11
                )
            })
        })?;
    }
    Ok(bindings)
}

fn run(args: Args, mut nav: Option<&mut Navigation>) -> Result<Effect> {
    let source = args
        .source
        .as_ref()
        .ok_or("specify a Brainfuck artifact (see --help)")?;
    let program = compile(&fs::read(source)?)?;
    let mut vm = Vm::new(30_000)?;
    let mut pipe = Pipe::default();
    let layout = if args.native {
        if vm.resume(&program, &mut pipe, 5_000_000, &mut ())? != Stop::WaitingForInput {
            return Err("Native core must initialize and wait for input".into());
        }
        let layout = bridge::Layout::decode(&pipe.output, vm.tape.bytes())?;
        pipe.output.clear();
        Some(layout)
    } else {
        None
    };
    if args.combat_intelligence_preview && !args.native {
        return Err("--combat-intelligence-preview requires --native".into());
    }
    let mut feedback = bfsdl::combat_feedback::Feedback::default();
    let graphical_mode = args.native || args.hybrid;
    let size = args
        .size
        .unwrap_or(if args.native { (320, 200) } else { (240, 150) });
    let mut fov = args.fov.unwrap_or(90.0);
    let rays = args.rays.unwrap_or(size.0);
    let mut lens = if args.native {
        Some(native::Lens::new(size, rays, fov)?)
    } else {
        None
    };
    let mut native_renderer = native::Renderer::default();
    native_renderer.enable_hostility_preview(args.hostility_preview);
    native_renderer.combat_intelligence_preview = args.combat_intelligence_preview;
    let sdl = sdl3::init()?;
    let video = sdl.video()?;
    let mut window = video
        .window("Arithmetic Warfare", 1000, 580)
        .resizable()
        .position_centered()
        .build()?;
    if args.fullscreen {
        window.set_fullscreen(true)?;
    }
    let mut input = Controls::new(args.combat_input || graphical_mode);
    let mut bindings = load_bindings(args.bindings.as_deref())?;
    let mut packets = vec![135, u8::from(!args.monochrome)];
    input.focus(window.has_input_focus() || args.mouse_off, &mut packets);
    let mut display = Display {
        canvas: create_renderer(window, None)?,
        mouse: sdl.mouse(),
        captured: false,
    };
    display.capture(!args.mouse_off && input.focused);
    let creator = display.canvas.texture_creator();
    let mut texture = if graphical_mode {
        let mut texture =
            creator.create_texture_streaming(PixelFormat::RGB24, size.0 as u32, size.1 as u32)?;
        texture.set_scale_mode(ScaleMode::Nearest);
        Some(texture)
    } else {
        None
    };
    let mut pixels = Vec::new();
    let mut graphical = hybrid::Options {
        minimap: true,
        effects: !args.reduced_effects,
        monochrome: args.monochrome,
    };
    let mut decode = Samples::default();
    let mut compose = Samples::default();
    let mut projection = Samples::default();
    let mut protocol = Samples::default();
    let mut upload = Samples::default();
    let mut frame_total = Samples::default();
    let mut payload_bytes = 0;
    let mut events = sdl.event_pump()?;
    let mut clock = Clock::default();
    let start = Instant::now();
    // Opt-in runner measurement. Normal interactive scheduling is unchanged.
    let benchmark_60 = args.native
        && args.seconds.is_some()
        && std::env::var_os("BFENGINE_SDL_BENCH_60").as_deref() == Some(std::ffi::OsStr::new("1"));
    let target_fps = args.fps.unwrap_or(if benchmark_60 {
        NativeFps::Sixty
    } else {
        NativeFps::Thirty
    });
    let mut pacer = FramePacer::new(start, target_fps);
    let mut dropped_frames = 0;
    if let Some(layout) = &layout {
        let world = layout.snapshot(vm.tape.bytes())?;
        bindings.set_context_weapon(
            world.precise_vertical.then_some(world.hud[1]),
            &mut input,
            &mut packets,
        );
    }
    let mut hitboxes = false;
    let mut weapon_motion = native::WeaponMotion::default();
    let mut spatial_actors = spatial_protocol::SpatialActors::default();
    spatial_actors.extended_knife = args.extended_knife;
    spatial_actors.enable_gunplay_preview(args.gunplay_preview);
    spatial_actors.enable_combat_intelligence(args.combat_intelligence_preview);
    let mut enemy_motion = native::EnemyMotion::default();
    let mut planar_camera = native::PlanarCamera::default();
    let mut stance_camera = native::StanceCamera::default();
    let mut native_snapshot = Samples::default();
    let mut native_dda = Samples::default();
    let mut native_raster = Samples::default();
    let mut native_viewmodel = Samples::default();
    let mut native_actor_raster = Samples::default();
    let mut native_scene: [Samples; 3] = std::array::from_fn(|_| Samples::default());
    let mut native_spatial = Samples::default();
    let mut frame_interval = Samples::default();
    let mut last_presented: Option<Instant> = None;
    let mut last = start;
    let mut window_ticks = 2;
    let mut ticks = 0u64;
    let validation = validation_script(&args);
    let mut frames = 0u64;
    let mut finished = false;
    let mut finished_at = None;
    let mut fullscreen = args.fullscreen;
    let mut latency_start = None;
    let (mut update, mut render, mut present, mut latency) = (
        Samples::default(),
        Samples::default(),
        Samples::default(),
        Samples::default(),
    );
    let mut outcome = Effect::Exit;
    let mut menu_requested = false;
    if let Some(nav) = nav.as_deref_mut() {
        nav.dispatch(Action::Loaded);
    }
    'session: loop {
        if menu_requested {
            let model = nav.as_deref_mut().expect("interactive session");
            match menu(&mut display, &mut events, model, "")? {
                Effect::ResumeInput => {
                    input.focus(display.canvas.window().has_input_focus(), &mut packets);
                    if input.paused {
                        input.pause(&mut packets);
                    }
                    bindings.reset();
                    weapon_motion = native::WeaponMotion::default();
                    last = Instant::now();
                    pacer = FramePacer::new(last, target_fps);
                    last_presented = None;
                    display.capture(!args.mouse_off && input.focused);
                }
                result => {
                    outcome = result;
                    break;
                }
            }
            menu_requested = false;
        }
        let now = Instant::now();
        if args
            .seconds
            .is_some_and(|seconds| now.duration_since(start) >= Duration::from_secs(seconds))
        {
            break;
        }
        for event in events.poll_iter().take(256) {
            let before = packets.len();
            let paused = input.paused;
            let focused = input.focused;
            match event {
                Event::Quit { .. }
                | Event::Window {
                    win_event: WindowEvent::CloseRequested,
                    ..
                } => break 'session,
                Event::KeyDown {
                    keycode: Some(Keycode::X),
                    ..
                } if nav.is_none() => break 'session,
                Event::KeyDown {
                    keycode: Some(key @ (Keycode::F6 | Keycode::F7)),
                    repeat: false,
                    ..
                } if args.native => {
                    fov = native::step_fov(fov, key == Keycode::F7);
                    lens = Some(native::Lens::new(size, rays, fov)?);
                }
                Event::KeyDown {
                    keycode: Some(Keycode::F8),
                    repeat: false,
                    ..
                } if spatial_actors.active() => hitboxes = !hitboxes,
                Event::KeyDown {
                    keycode: Some(Keycode::M),
                    repeat: false,
                    ..
                } if graphical_mode => graphical.minimap = !graphical.minimap,
                Event::KeyDown {
                    keycode: Some(Keycode::F11),
                    repeat: false,
                    ..
                } => {
                    fullscreen = !fullscreen;
                    display.canvas.window_mut().set_fullscreen(fullscreen)?;
                }
                Event::Window {
                    win_event: WindowEvent::FocusGained,
                    ..
                } => input.focus(true, &mut packets),
                Event::Window {
                    win_event: WindowEvent::FocusLost,
                    ..
                } => {
                    if nav.is_some() && !input.paused {
                        packets.clear();
                        packets.extend([137, 0]);
                    }
                    input.focus(false, &mut packets);
                }
                Event::Window {
                    win_event:
                        WindowEvent::Resized(_, _)
                        | WindowEvent::PixelSizeChanged(_, _)
                        | WindowEvent::Exposed,
                    ..
                } if finished => {
                    display.draw(&frame::decode(&pipe.output))?;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    repeat: false,
                    ..
                } if input.focused && !finished => {
                    if let Some(model) = nav.as_deref_mut() {
                        if !input.paused {
                            packets.clear();
                            packets.extend([137, 0]);
                            input.pause(&mut packets);
                        }
                        bindings.reset();
                        display.capture(false);
                        model.dispatch(Action::Pause);
                        menu_requested = true;
                        break;
                    }
                    input.pause(&mut packets);
                }
                Event::KeyDown {
                    keycode: Some(key),
                    repeat: false,
                    ..
                } => {
                    bindings.event(
                        &key.name(),
                        true,
                        &mut input,
                        &mut packets,
                        args.native,
                        spatial_actors.active(),
                    );
                }
                Event::KeyUp {
                    keycode: Some(key), ..
                } => {
                    bindings.event(
                        &key.name(),
                        false,
                        &mut input,
                        &mut packets,
                        args.native,
                        spatial_actors.active(),
                    );
                }
                Event::MouseMotion { xrel, yrel, .. } if display.captured => {
                    let aim_sensitivity = 1.0 - spatial_actors.ads_visual as f32 * 0.35;
                    let horizontal = xrel * args.sensitivity_x.unwrap_or(1.0) * aim_sensitivity;
                    input.relative(horizontal, &mut packets);
                    if graphical_mode {
                        let sign = if args.invert_y { -1.0 } else { 1.0 };
                        let vertical =
                            yrel * args.sensitivity_y.unwrap_or(0.12) * sign * aim_sensitivity;
                        input.vertical(vertical, &mut packets);
                        if spatial_actors.active() && !args.reduced_effects {
                            weapon_motion.push(horizontal, vertical / 0.12, Instant::now());
                        }
                    }
                }
                Event::MouseButtonDown { mouse_btn, .. } if display.captured => {
                    if let Some(source) = mouse_binding(mouse_btn) {
                        bindings.event(
                            source,
                            true,
                            &mut input,
                            &mut packets,
                            args.native,
                            spatial_actors.active(),
                        );
                    }
                }
                Event::MouseButtonUp { mouse_btn, .. } => {
                    if let Some(source) = mouse_binding(mouse_btn) {
                        bindings.event(
                            source,
                            false,
                            &mut input,
                            &mut packets,
                            args.native,
                            spatial_actors.active(),
                        );
                    }
                }
                _ => {}
            }
            if paused != input.paused || focused != input.focused {
                if !finished && input.paused {
                    if let Some(model) = nav.as_deref_mut() {
                        model.dispatch(Action::Pause);
                        menu_requested = true;
                    }
                }
                bindings.reset();
                weapon_motion = native::WeaponMotion::default();
                display.capture(!finished && !args.mouse_off && input.focused && !input.paused);
            }
            if menu_requested {
                break;
            }
            if packets.len() != before {
                latency_start.get_or_insert_with(Instant::now);
            }
        }
        if menu_requested {
            continue;
        }
        if !finished {
            let due = clock.add(now.duration_since(last));
            last = now;
            // Consume one tick at a time while the contextual action is held.
            // A switch committed by BFVM can then remap the button before the next tick.
            let batches = if bindings.context_held() || validation {
                due.max(1)
            } else {
                1
            };
            let batch_ticks = if batches > 1 { 1 } else { due };
            for _ in 0..batches {
                if batch_ticks != 0 {
                    if validation {
                        packets.extend(validation_input(ticks));
                    }
                    packets.extend([128, batch_ticks]);
                }
                if !packets.is_empty() {
                    pipe.bytes.extend(packets.drain(..));
                    let started = Instant::now();
                    let stop = if args.native {
                        let mut queries = 0;
                        loop {
                            let stop = vm.resume(&program, &mut pipe, 5_000_000, &mut ())?;
                            if stop != Stop::WaitingForInput
                                || !spatial_protocol::is_host_request(&pipe.output)
                            {
                                break stop;
                            }
                            queries += 1;
                            if queries > 32 {
                                return Err(
                                    "Native core exceeded its per-batch spatial query limit".into(),
                                );
                            }
                            let spatial_started = Instant::now();
                            let world = layout.as_ref().unwrap().snapshot(vm.tape.bytes())?;
                            if args.combat_intelligence_preview {
                                if let Some(index) = feedback.observe(&world) {
                                    spatial_actors.confirmed_hit(index, &world);
                                }
                            }
                            let reply = spatial_actors.service(&pipe.output, &world);
                            if args.combat_intelligence_preview {
                                feedback.query(&pipe.output, reply);
                            }
                            native_spatial.push(spatial_started.elapsed());
                            pipe.output.clear();
                            pipe.bytes.push_front(reply);
                        }
                    } else {
                        vm.run(&program, &mut pipe)?
                    };
                    if stop == Stop::QuantumExpired {
                        return Err("Native core exceeded its per-batch dispatch limit".into());
                    }
                    if !args.native
                        && (pipe.output.starts_with(b"BFN\x01")
                            || pipe.output.starts_with(b"BFN\x02")
                            || pipe.output.starts_with(b"BFN\x03"))
                    {
                        return Err("This artifact requires --native".into());
                    }
                    finished = stop == Stop::Finished;
                    if args.native && !finished && !pipe.output.is_empty() {
                        return Err(
                            "Native core emitted unexpected output outside startup or ending"
                                .into(),
                        );
                    }
                    if batch_ticks != 0 {
                        update.push(started.elapsed());
                    }
                    if args.native && !finished {
                        let world = layout.as_ref().unwrap().snapshot(vm.tape.bytes())?;
                        bindings.set_context_weapon(
                            (world.precise_vertical || spatial_actors.active())
                                .then_some(world.hud[1]),
                            &mut input,
                            &mut packets,
                        );
                        if args.combat_intelligence_preview {
                            if let Some(index) = feedback.observe(&world) {
                                spatial_actors.confirmed_hit(index, &world);
                            }
                        }
                        let sampled_at = Instant::now();
                        planar_camera.observe(&world, sampled_at);
                        enemy_motion.observe(&world, sampled_at);
                    }
                    ticks += u64::from(batch_ticks);
                    if !args.native {
                        window_ticks += batch_ticks;
                    }
                    if finished {
                        finished_at = Some(Instant::now());
                        display.capture(false);
                        if let Some(model) = nav.as_deref_mut() {
                            model.dispatch(Action::End(pipe.output.ends_with(b"VICTORY\n")));
                            menu_requested = true;
                        } else {
                            display.draw(&frame::decode(&pipe.output))?;
                        }
                    }
                }
                if finished {
                    break;
                }
            }
            let presentation = (!finished && args.native)
                .then(|| pacer.poll(Instant::now()))
                .flatten();
            if let Some(skipped) = presentation {
                let frame_started = Instant::now();
                dropped_frames += skipped;
                let started = Instant::now();
                let world = layout.as_ref().unwrap().snapshot(vm.tape.bytes())?;
                native_snapshot.push(started.elapsed());
                let started = Instant::now();
                let eye = stance_camera.eye(&world, started);
                planar_camera.observe(&world, started);
                enemy_motion.observe(&world, started);
                let origin = planar_camera.origin(&world, started);
                let dda = native_renderer.draw_with_pose(
                    &world,
                    if spatial_actors.ads_visual > 0.0 {
                        native::Lens::new(
                            size,
                            rays,
                            (fov - spatial_actors.ads_visual * 12.0).max(60.0),
                        )?
                    } else {
                        lens.unwrap()
                    },
                    graphical,
                    &mut pixels,
                    |ch| BASIC_FONTS.get(ch),
                    native::RenderPose {
                        origin,
                        eye_subunits: eye,
                        hitboxes,
                        kinetic_weapon: spatial_actors.active().then_some(native::WeaponPose {
                            sprint: spatial_actors.sprint_visual,
                            sliding: spatial_actors.sliding,
                            sway: weapon_motion.sample(started),
                            vibration: args.weapon_vibration.unwrap_or(0.40),
                            ads: spatial_actors.ads_visual,
                            rifle_recoil: spatial_actors.rifle_recoil(),
                            layered_viewmodel: args.layered_viewmodel,
                            spread: spatial_actors.gunplay_reticle(&world),
                        }),
                        enemies: if spatial_actors.active() {
                            spatial_actors.positions(&world)
                        } else {
                            enemy_motion.positions(started)
                        },
                    },
                );
                let elapsed = started.elapsed();
                native_dda.push(dda);
                native_raster.push(elapsed.saturating_sub(dda));
                for (samples, duration) in
                    native_scene.iter_mut().zip(native_renderer.scene_times())
                {
                    samples.push(duration);
                }
                native_actor_raster.push(native_renderer.actor_raster_time());
                native_viewmodel.push(native_renderer.viewmodel_time());
                if args.combat_intelligence_preview {
                    feedback.draw(&mut pixels, size, args.reduced_effects, args.monochrome);
                }
                compose.push(elapsed);
                let capture = (frames == 0)
                    .then_some(args.capture_frame.as_deref())
                    .flatten();
                if let Some((uploaded, presented)) =
                    display.draw_pixels(texture.as_mut().unwrap(), &pixels, size, capture)?
                {
                    frames += 1;
                    let stamp = Instant::now();
                    if let Some(previous) = last_presented.replace(stamp) {
                        frame_interval.push(stamp.duration_since(previous));
                    }
                    upload.push(uploaded);
                    present.push(presented);
                    frame_total.push(frame_started.elapsed());
                    if let Some(stamp) = latency_start.take() {
                        latency.push(stamp.elapsed());
                    }
                }
            } else if !finished && !args.native && window_ticks >= 2 {
                let frame_started = Instant::now();
                window_ticks %= 2;
                pipe.bytes.push_back(133);
                let started = Instant::now();
                pipe.first_output = None;
                vm.run(&program, &mut pipe)?;
                let generated = Instant::now();
                render.push(generated.duration_since(started));
                if let Some(texture) = texture.as_mut() {
                    if let Some(first) = pipe.first_output {
                        projection.push(first.duration_since(started));
                        protocol.push(generated.duration_since(first));
                    }
                    let started = Instant::now();
                    let frame = hybrid::decode(&pipe.output)?;
                    decode.push(started.elapsed());
                    payload_bytes = pipe.output.len();
                    let started = Instant::now();
                    hybrid::compose(&frame, size, graphical, &mut pixels, |ch| {
                        BASIC_FONTS.get(ch)
                    });
                    compose.push(started.elapsed());
                    pipe.output.clear();
                    let capture = (frames == 0)
                        .then_some(args.capture_frame.as_deref())
                        .flatten();
                    if let Some((uploaded, presented)) =
                        display.draw_pixels(texture, &pixels, size, capture)?
                    {
                        frames += 1;
                        upload.push(uploaded);
                        present.push(presented);
                        frame_total.push(frame_started.elapsed());
                        if let Some(stamp) = latency_start.take() {
                            latency.push(stamp.elapsed());
                        }
                    }
                } else if let Some(end) = pipe.output.iter().rposition(|byte| *byte == frame::END) {
                    let started = Instant::now();
                    let visible = display
                        .draw(&frame::decode(&frame::terminal_order(&pipe.output[..end])))?;
                    pipe.output.drain(..=end);
                    if visible {
                        frames += 1;
                        present.push(started.elapsed());
                        if let Some(stamp) = latency_start.take() {
                            latency.push(stamp.elapsed());
                        }
                    }
                }
            }
        } else {
            packets.clear();
        }
        thread::sleep(Duration::from_millis(1));
    }
    let active = finished_at
        .unwrap_or_else(Instant::now)
        .duration_since(start);
    eprintln!(
        "seconds={:.3} active_seconds={:.3} frames={frames} fps={:.2} ticks={ticks} dropped_wall_ticks={} retained_vm_bytes={} finished={finished}",
        start.elapsed().as_secs_f64(),
        active.as_secs_f64(),
        frames as f64 / active.as_secs_f64().max(f64::EPSILON),
        clock.dropped(),
        program.retained_bytes() + vm.tape.bytes().len()
    );
    update.report("tick_batch");
    render.report("brainfuck_render");
    present.report("sdl_present");
    latency.report("input_to_present");
    if args.hybrid {
        upload.report("texture_upload");
        frame_total.report("frame_total");
        projection.report("brainfuck_projection");
        protocol.report("brainfuck_protocol");
        decode.report("hybrid_decode");
        compose.report("hybrid_composition");
        eprintln!("hybrid_payload_bytes={payload_bytes}");
    } else if args.native {
        native_snapshot.report("native_snapshot");
        native_dda.report("native_dda");
        native_raster.report("native_raster");
        for (samples, name) in native_scene.into_iter().zip([
            "native_floor_and_sky",
            "native_walls",
            "native_hud_and_reticle",
        ]) {
            samples.report(name);
        }
        native_actor_raster.report("native_actor_raster");
        native_viewmodel.report("native_viewmodel");
        native_spatial.report("native_spatial_query");
        frame_interval.report("frame_interval");
        compose.report("native_render");
        frame_total.report("frame_total");
        upload.report("texture_upload");
        eprintln!(
            "native_fov={fov} native_rays={rays} dropped_frames={dropped_frames} target_fps={}",
            target_fps.hz()
        );
    }
    if args.seconds.is_some() && frames == 0 {
        return Err("no frames presented".into());
    }
    Ok(outcome)
}

fn preferences_path() -> Option<PathBuf> {
    let root = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }?;
    Some(root.join("ArithmeticWarfare").join("preferences.txt"))
}

fn save_preferences(path: Option<&std::path::Path>, preferences: interface::Preferences) {
    let Some(path) = path else { return };
    let result = fs::create_dir_all(path.parent().expect("preferences directory"))
        .and_then(|()| preferences.save(path));
    if let Err(error) = result {
        eprintln!("Could not save game preferences: {error}");
    }
}

fn launcher() -> Result<()> {
    let exe = std::env::current_exe()?;
    let assets = exe.parent().ok_or("Cannot locate the game installation")?;
    let mut nav = Navigation::default();
    let mut message = String::new();
    let path = preferences_path();
    if let Some(path) = &path {
        match fs::read_to_string(path) {
            Ok(text) => match interface::Preferences::decode(&text) {
                Some(preferences) => nav.preferences = preferences,
                None => message = "Invalid preferences. Using defaults.".into(),
            },
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => {
                eprintln!("Could not read game preferences: {error}");
                message = "Preferences unavailable. Using defaults.".into();
            }
        }
    }
    let mut pending = Effect::None;
    loop {
        let previous = nav.preferences;
        let effect = match pending {
            Effect::Load(_) => pending,
            Effect::Exit => return Ok(()),
            _ => {
                let sdl = sdl3::init()?;
                let video = sdl.video()?;
                let window = video
                    .window("Arithmetic Warfare", 1000, 580)
                    .resizable()
                    .position_centered()
                    .build()?;
                let mut events = sdl.event_pump()?;
                let mut display = Display {
                    canvas: create_renderer(window, None)?,
                    mouse: sdl.mouse(),
                    captured: false,
                };
                menu(&mut display, &mut events, &mut nav, &message)?
            }
        };
        if previous != nav.preferences {
            save_preferences(path.as_deref(), nav.preferences);
        }
        match effect {
            Effect::Exit => return Ok(()),
            Effect::Load(scenario) => {
                let source = assets.join(scenario.filename());
                let bindings = assets.join("bindings.example.txt");
                let args = Args {
                    source: Some(source),
                    bindings: bindings.is_file().then_some(bindings),
                    native: true,
                    size: Some(nav.preferences.size()),
                    fps: Some(NativeFps::parse(Some(&nav.preferences.fps().to_string()))?),
                    reduced_effects: nav.preferences.reduced_effects,
                    layered_viewmodel: nav.preferences.layered_viewmodel,
                    ..Args::default()
                };
                let previous = nav.preferences;
                let result = run(args, Some(&mut nav));
                if previous != nav.preferences {
                    save_preferences(path.as_deref(), nav.preferences);
                }
                match result {
                    Ok(effect) => {
                        pending = effect;
                        message.clear();
                    }
                    Err(error) => {
                        eprintln!("Cannot start or continue {}: {error}", scenario.filename());
                        let preferences = nav.preferences;
                        nav = Navigation::default();
                        nav.preferences = preferences;
                        nav.dispatch(Action::Play);
                        nav.dispatch(Action::Select(scenario));
                        nav.dispatch(Action::LoadFailed);
                        pending = Effect::None;
                        message = format!("Check the installation: {}", scenario.filename());
                    }
                }
            }
            _ => pending = Effect::None,
        }
    }
}

fn load_ballistic_config(
    args: &Args,
) -> Result<bfsdl::settings::Loaded<bfsdl::ballistic_config::Config>> {
    let directory = std::env::current_exe()?.with_file_name("config");
    Ok(bfsdl::settings::load(
        &directory,
        args.ballistic_config.as_deref(),
        "ballistics.toml",
        include_str!("../../config/ballistics.toml"),
        bfsdl::ballistic_config::Config::parse,
    )?)
}

pub(crate) fn main() -> Result<()> {
    if std::env::args_os().len() == 1 {
        return launcher();
    }
    if let Some(args) = options()? {
        if args.ballistic_study {
            let loaded = load_ballistic_config(&args)?;
            println!("{}", bfsdl::settings::diagnostic("ballistics", &loaded));
            if !args.dump_effective_config {
                for distance in [512, 1024, 4096] {
                    for ads in [false, true] {
                        let results =
                            bfsdl::ballistic_lab::compare(loaded.value, distance, 60, ads);
                        println!(
                            "{distance} ads={ads} Estrato={:?} MP5={:?}",
                            results[0], results[1]
                        );
                    }
                }
            }
        } else if args.ballistic_combat_lab && args.dump_effective_config {
            let profile = load_ballistic_config(&args)?;
            println!("schema_version = 2\nmode = \"ballistic_combat_lab\"");
            let origin = profile
                .source
                .as_ref()
                .map(|path| path.to_string_lossy())
                .unwrap_or_else(|| "embedded:ballistics.toml".into());
            println!("source = {origin:?}");
            println!("profile = {:?}", format!("{:?}", profile.value));
            println!(
                "mp5 = {}\narmed = {}\ncompiler = {}",
                args.ballistic_mp5, args.ballistic_armed, args.ballistic_compiler
            );
        } else if args.dump_effective_config {
            native_preview::dump_effective_config(&args)?;
        } else if args.native_core_preview {
            native_preview::run(args)?;
        } else {
            run(args, None)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use bfvm::io::Stream;
    use std::io::Cursor;

    #[test]
    #[ignore = "requires a graphical SDL driver or SDL dummy"]
    fn launcher_menu_presents_with_sdl() {
        let sdl = sdl3::init().unwrap();
        let video = sdl.video().unwrap();
        let window = video
            .window("Arithmetic Warfare", 640, 360)
            .build()
            .unwrap();
        let mut display = Display {
            canvas: create_renderer(window, None).unwrap(),
            mouse: sdl.mouse(),
            captured: false,
        };
        let mut nav = Navigation::default();
        assert!(display.draw(&interface::menu_rows(&nav, "", None)).unwrap());
        nav.dispatch(Action::Play);
        assert!(display.draw(&interface::menu_rows(&nav, "", None)).unwrap());
        nav.dispatch(Action::Select(interface::Scenario::Genesis550));
        nav.dispatch(Action::Loaded);
        nav.dispatch(Action::Pause);
        assert!(display.draw(&interface::menu_rows(&nav, "", None)).unwrap());
    }

    #[test]
    fn visual_campaign_native_replays() {
        let Some(directory) = std::env::var_os("BFENGINE_VISUAL_FIXTURES").map(PathBuf::from)
        else {
            eprintln!("CI fixture directory unavailable");
            return;
        };
        let code = fs::read(directory.join("visual-evolution-hybrid-campaign.bf")).unwrap();
        let program = compile(&code).unwrap();
        for (file, ending) in [("victory.input", "VICTORY\n"), ("defeat.input", "DEFEAT\n")] {
            let mut recording = vec![133];
            recording.extend(fs::read(directory.join(file)).unwrap());
            let mut pipe = Pipe {
                bytes: recording.into(),
                ..Pipe::default()
            };
            let mut vm = Vm::new(30_000).unwrap();
            assert_eq!(vm.run(&program, &mut pipe).unwrap(), Stop::Finished);
            let first = hybrid::decode(&pipe.output[..1679]).unwrap();
            assert_eq!(first.hud[7], 1);
            assert!(pipe.output.ends_with(ending.as_bytes()), "{file}");
        }
    }

    #[test]
    fn visual_sdl_resize_fullscreen_and_focus() {
        if std::env::var_os("BFENGINE_VISUAL_FIXTURES").is_none() {
            return;
        }
        let sdl = sdl3::init().unwrap();
        let video = sdl.video().unwrap();
        let mut window = video
            .window("Validation", 640, 400)
            .resizable()
            .build()
            .unwrap();
        window.set_size(800, 500).unwrap();
        assert_eq!(window.size(), (800, 500));
        window.set_fullscreen(true).unwrap();
        window.set_fullscreen(false).unwrap();
        let mut input = Controls::new(true);
        let mut packets = Vec::new();
        input.focus(true, &mut packets);
        input.key('w', true, &mut packets);
        input.key('a', true, &mut packets);
        input.relative(3.0, &mut packets);
        input.vertical(-2.0, &mut packets);
        input.mouse(true, &mut packets);
        input.focus(false, &mut packets);
        assert!(packets.starts_with(&[129, 1, 129, 5, 130, 3, 0, 138, 10, 132, 1]));
        assert!(packets.ends_with(&[129, 0, 131, 0, 134]));
    }

    #[test]
    fn relative_replay_matches_terminal_bytes_and_state() {
        let mut input = Controls::default();
        let mut packets = vec![135, 1];
        input.focus(true, &mut packets);
        input.key('w', true, &mut packets);
        for _ in 0..5 {
            input.relative(257.0, &mut packets);
        }
        input.mouse(true, &mut packets);
        input.mouse(false, &mut packets);
        packets.extend([128, 12, 133, 0]);
        let source = include_bytes!("../../realtime.bf");
        let program = compile(source).unwrap();
        let mut gui_vm = Vm::new(30_000).unwrap();
        let mut gui = Pipe {
            bytes: packets.clone().into(),
            ..Pipe::default()
        };
        assert_eq!(gui_vm.run(&program, &mut gui).unwrap(), Stop::Finished);
        let mut terminal_vm = Vm::new(30_000).unwrap();
        let mut terminal = Stream {
            input: Cursor::new(packets),
            output: Vec::new(),
        };
        assert_eq!(
            terminal_vm.run(&program, &mut terminal).unwrap(),
            Stop::Finished
        );
        assert_eq!(gui.output, terminal.output);
        assert_eq!(gui_vm.tape.pointer(), terminal_vm.tape.pointer());
        assert_eq!(gui_vm.tape.bytes(), terminal_vm.tape.bytes());
        let end = gui
            .output
            .iter()
            .position(|&byte| byte == frame::END)
            .unwrap();
        let cells = frame::decode(&frame::terminal_order(&gui.output[..end]));
        let text = cells
            .iter()
            .map(|row| {
                row.iter()
                    .map(|cell| char::from(cell.byte))
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("ANGLE 5"), "{text}");
        assert!(text.contains("MAG 5"), "{text}");
        assert_eq!(cells[0][0].ink, 6);
    }
}
