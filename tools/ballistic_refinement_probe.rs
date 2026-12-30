//! Compilar con rustc y enlazar con la biblioteca bfsdl del checkpoint a medir.
use bfsdl::{
    native_presentation::Presentation,
    native_world::{Lab, TickInput, WorldEvent},
    GpuViewmodel,
};
use std::{error::Error, hint::black_box, io::Write, path::Path, time::Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let output = std::env::args().nth(1).ok_or("falta directorio de salida")?;
    let output = Path::new(&output);
    std::fs::create_dir_all(output)?;
    let mut lab = Lab::ballistic_compiler_lab(Default::default(), Default::default(), true)?;
    for _ in 0..20 {
        lab.step(TickInput::default(), |_| {});
    }
    assert_eq!(lab.combat().weapon().weapon, bfsdl::native_core::Weapon::Rifle);
    let mut pose = Presentation::default()
        .gpu_pistol_pose(&lab, (0., 0.), 0., true, true)
        .ok_or("falta pose")?;
    let mut mesh = GpuViewmodel::default();
    let capacity = mesh.reserve_for_ascension()? + GpuViewmodel::mp5_vertex_count()?;
    mesh.vertices.reserve_exact(capacity);
    for (name, ads, reload) in [("reposo", 0., 0), ("ads", 1., 0), ("recarga", 0., 25)] {
        pose.ads = ads;
        pose.reload = reload;
        mesh.prepare_ascension_with_mp5(pose, 120, false, 0, 0, 0., 0., 0., true)?;
        let mut file = std::io::BufWriter::new(std::fs::File::create(output.join(format!("{name}.bin")))?);
        for vertex in &mesh.vertices {
            for value in vertex {
                file.write_all(&value.to_le_bytes())?;
            }
        }
        file.flush()?;
    }
    std::fs::write(output.join("skin.rgb"), GpuViewmodel::skin_rgb())?;
    let start = Instant::now();
    for i in 0..1000 {
        pose.ads = (i % 31) as f32 / 30.;
        mesh.prepare_ascension_with_mp5(pose, 120, false, 0, 0, 0., 0., 0., true)?;
        black_box(mesh.vertices.as_slice());
    }
    println!(
        "viewmodel_us={:.2} vertices={} capacity={}",
        start.elapsed().as_secs_f64() * 1000.,
        mesh.vertices.len(),
        mesh.vertices.capacity()
    );
    let mut elapsed = std::time::Duration::ZERO;
    for iteration in 0..300 {
        let mut lab = Lab::ballistic_compiler_lab(Default::default(), Default::default(), true)?;
        let mut attacks = 0;
        let start = Instant::now();
        for tick in 1..=180 {
            lab.step(TickInput::default(), |event| {
                attacks += u32::from(matches!(event, WorldEvent::PlayerDamaged { .. }));
            });
            if iteration == 0 && tick % 15 == 0 {
                let state = lab.snapshot();
                let boss = state.actors[0].ok_or("falta jefe")?;
                let dx = boss.body.center.x - state.player.position.x;
                let dy = boss.body.center.y - state.player.position.y;
                println!(
                    "tick={tick} distance={:.2} intent={} attacks={attacks}",
                    f64::from(dx).hypot(f64::from(dy)),
                    boss.visual_intent
                );
            }
        }
        elapsed += start.elapsed();
        black_box(lab.snapshot());
    }
    println!("simulation_us={:.2}", elapsed.as_secs_f64() * 1e6 / 54_000.);
    Ok(())
}
