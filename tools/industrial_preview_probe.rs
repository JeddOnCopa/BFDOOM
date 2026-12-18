//! Matched headless frame capture and timing for both native graphics profiles.
use bfsdl::{
    graphics_profile::GraphicsProfile,
    hybrid::Options,
    industrial::Surface,
    native_core::Input,
    native_player::PlayerInput,
    native_presentation::Presentation,
    native_world::{Lab, TickInput},
};
use font8x8::{UnicodeFonts, BASIC_FONTS};
use std::{
    io::Write,
    path::Path,
    time::{Duration, Instant},
};

fn ppm(path: &Path, size: (usize, usize), pixels: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    write!(file, "P6\n{} {}\n255\n", size.0, size.1)?;
    file.write_all(pixels)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("expected evidence directory")?;
    let output = Path::new(&output);
    for (i, surface) in Surface::ALL.into_iter().enumerate() {
        let mut pixels = Vec::with_capacity(128 * 128 * 3);
        for y in 0..128 {
            for x in 0..128 {
                pixels.extend(surface.sample(x as f64 / 128.0, y as f64 / 128.0, 1.0));
            }
        }
        ppm(
            &output.join(format!("material-{i}.ppm")),
            (128, 128),
            &pixels,
        )?;
    }
    for size in [(640, 360), (960, 540)] {
        let mut labs = [Lab::gunplay()?, Lab::gunplay()?];
        let mut renderers = [Presentation::default(), Presentation::default()];
        renderers[1].set_graphics_profile(GraphicsProfile::Industrial);
        let mut buffers = [Vec::new(), Vec::new()];
        let mut samples = [Vec::new(), Vec::new()];
        let started = Instant::now();
        let mut shots = 0;
        let mut moved = false;
        for tick in 0..130 {
            let before = labs[0].player().position;
            let input = TickInput {
                player: PlayerInput {
                    forward: (12..50).contains(&tick),
                    right: (64..95).contains(&tick),
                    yaw_delta: if (32..52).contains(&tick) { 1 } else { 0 },
                    ..PlayerInput::default()
                },
                combat: Input {
                    fire: matches!(tick, 25 | 45 | 76 | 103),
                    ..Input::default()
                },
                ..TickInput::default()
            };
            let time = started + Duration::from_nanos(tick * 16_666_667);
            for (renderer, lab) in renderers.iter_mut().zip(labs.iter_mut()) {
                renderer.step(lab, input, time);
            }
            assert_eq!(labs[0].player(), labs[1].player());
            assert_eq!(labs[0].combat().snapshot(), labs[1].combat().snapshot());
            shots = labs[0].stats().shots;
            moved |= before != labs[0].player().position;
            for i in [tick as usize % 2, 1 - tick as usize % 2] {
                let start = Instant::now();
                renderers[i].draw(
                    &labs[i],
                    size,
                    size.0,
                    90.0,
                    Options {
                        minimap: false,
                        effects: true,
                        monochrome: false,
                    },
                    &mut buffers[i],
                    |ch| BASIC_FONTS.get(ch),
                    time,
                    false,
                    false,
                    (0.0, 0.0),
                    0.0,
                    false,
                    (0, 0),
                )?;
                if tick >= 10 {
                    samples[i].push(start.elapsed().as_nanos());
                }
            }
            // At the first frame both presentations have the same visual history.
            if tick == 0 {
                assert_ne!(buffers[0], buffers[1]);
                for (i, name) in ["reference", "industrial"].iter().enumerate() {
                    ppm(
                        &output.join(format!("{name}-{}.ppm", size.1)),
                        size,
                        &buffers[i],
                    )?;
                }
            }
        }
        assert!(moved && shots > 0);
        for (i, name) in ["reference", "industrial"].iter().enumerate() {
            let data = &mut samples[i];
            data.sort_unstable();
            let at = |p: usize| data[(data.len() * p).div_ceil(100) - 1] as f64 / 1e6;
            println!(
                "{name} {}x{} draws={} shots={shots} P50={:.3} P95={:.3} P99={:.3} max={:.3} ms",
                size.0,
                size.1,
                data.len(),
                at(50),
                at(95),
                at(99),
                at(100)
            );
        }
    }
    Ok(())
}
