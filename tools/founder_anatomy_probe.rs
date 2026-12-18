//! Isolated model viewer capture using the production software viewmodel rasterizer.
use bfsdl::{
    anatomy::{draw_anatomy, founder_mesh},
    industrial::Surface,
};
use std::{io::Write, path::Path, time::Instant};

const SIZE: (usize, usize) = (512, 512);

fn background(rgb: &mut [u8]) {
    for (i, p) in rgb.chunks_exact_mut(3).enumerate() {
        let tile = Surface::Panel.sample(
            (i % SIZE.0) as f64 / 512.0,
            (i / SIZE.0) as f64 / 512.0,
            2.0,
        );
        p.copy_from_slice(&tile.map(|c| c / 3));
    }
}

fn capture(path: &Path, rgb: &[u8]) -> std::io::Result<()> {
    let mut file = std::fs::File::create(path)?;
    write!(file, "P6\n{} {}\n255\n", SIZE.0, SIZE.1)?;
    file.write_all(rgb)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("expected evidence directory")?;
    let output = Path::new(&output);
    let mesh = founder_mesh();
    let mut rgb = vec![0; SIZE.0 * SIZE.1 * 3];
    let mut depth = Vec::new();
    for (name, view, mirrored) in [
        ("palm", [0., 0.], false),
        ("dorsal", [std::f32::consts::PI, 0.], true),
        ("lateral", [1.48, 0.12], false),
        ("fps", [0.76, -0.70], false),
    ] {
        background(&mut rgb);
        draw_anatomy(&mut rgb, SIZE, &mut depth, &mesh.vertices, view, mirrored);
        assert!(depth.iter().filter(|&&value| value > 0.).count() > 2000);
        capture(&output.join(format!("anatomy-{name}.ppm")), &rgb)?;
    }
    println!(
        "{} vertices, {} triangles, {} CPU resource bytes per shared mesh",
        mesh.vertices.len(),
        mesh.triangles.len(),
        std::mem::size_of_val(mesh.vertices.as_slice())
            + std::mem::size_of_val(mesh.triangles.as_slice())
    );
    let mut times = Vec::new();
    for tick in 0..100 {
        let start = Instant::now();
        draw_anatomy(
            &mut rgb,
            SIZE,
            &mut depth,
            &mesh.vertices,
            [tick as f32 * 0.02, 0.1],
            false,
        );
        if tick >= 10 {
            times.push(start.elapsed().as_nanos());
        }
    }
    times.sort_unstable();
    let p95 = times[(times.len() * 95).div_ceil(100) - 1] as f64 / 1e6;
    println!("512×512 static drawing, P95 {p95:.3} ms");
    use bfsdl::anatomy_rig::{founder_rig, Pose, JOINTS};
    let rig = founder_rig();
    let mut skinned = Vec::with_capacity(mesh.vertices.len());
    for (i, blend) in [0., 0.25, 0.5, 0.75, 1.].into_iter().enumerate() {
        rig.skin(Pose::OPEN.blend(Pose::CURLED, blend), &mut skinned);
        background(&mut rgb);
        draw_anatomy(&mut rgb, SIZE, &mut depth, &skinned, [0.58, -0.25], false);
        capture(&output.join(format!("anatomy-curl-{i}.ppm")), &rgb)?;
    }
    rig.skin(Pose::RELAXED, &mut skinned);
    background(&mut rgb);
    draw_anatomy(&mut rgb, SIZE, &mut depth, &skinned, [-0.7, -0.4], true);
    capture(&output.join("anatomy-relaxed.ppm"), &rgb)?;
    let mut skin = Vec::new();
    let mut raster = Vec::new();
    for tick in 0..100 {
        let start = Instant::now();
        rig.skin(
            Pose::OPEN.blend(Pose::CURLED, tick as f32 / 100.),
            &mut skinned,
        );
        let end = Instant::now();
        draw_anatomy(
            &mut rgb,
            SIZE,
            &mut depth,
            &skinned,
            [tick as f32 * 0.02, 0.1],
            false,
        );
        if tick >= 10 {
            skin.push((end - start).as_nanos());
            raster.push(end.elapsed().as_nanos());
        }
    }
    for (name, samples) in [
        ("CPU skinning", &mut skin),
        ("skinned drawing", &mut raster),
    ] {
        samples.sort_unstable();
        let p95 = samples[(samples.len() * 95).div_ceil(100) - 1] as f64 / 1e6;
        println!("{name} P95 {p95:.3} ms");
    }
    println!(
        "{JOINTS} joints, {} rig bytes, {} output bytes per instance",
        rig.bytes(),
        std::mem::size_of_val(skinned.as_slice())
    );
    Ok(())
}
