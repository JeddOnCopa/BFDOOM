use bfsdl::native::hostility::GpuActors;
use std::{hint::black_box, time::Instant};

fn frame(tick: u64, count: usize) -> u64 {
    let mut checksum = 0_u64;
    for _ in 0..if count == 1 { 1 } else { count / 4 } {
        GpuActors::material_study(
            [0.0; 3],
            [1., 0.],
            true,
            tick,
            count == 1,
            Default::default(),
            |triangle, color, uv| {
                for component in triangle
                    .into_iter()
                    .flatten()
                    .chain(color)
                    .chain(uv.unwrap_or_default().into_iter().flatten())
                {
                    checksum = checksum.rotate_left(1) ^ u64::from(component.to_bits());
                }
            },
        );
    }
    checksum
}

fn main() {
    for count in [1, 4, 8, 16, 32] {
        for i in 0..30 {
            black_box(frame(i, count));
        }
        for rep in 0..5 {
            let start = Instant::now();
            let sum = (0..200).fold(0, |sum, tick| sum ^ black_box(frame(tick, count)));
            println!("{count},{rep},{},{sum}", start.elapsed().as_nanos() / 200);
        }
    }
}
