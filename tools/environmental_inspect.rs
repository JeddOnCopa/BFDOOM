//! Offline counterpart of the GPU preview's import step.
#[path = "../bfsdl/src/environmental_scene.rs"]
mod environmental_scene;

fn main() -> Result<(), String> {
    let file = std::env::args_os()
        .nth(1)
        .ok_or("usage: environmental_inspect FILE.obj")?;
    let start = std::time::Instant::now();
    let scene = environmental_scene::StaticScene::load(std::path::Path::new(&file))?;
    println!("import_us={}", start.elapsed().as_micros());
    println!("objects={} bounds={:?}", scene.objects.len(), scene.bounds);
    println!(
        "triangles={} upload_bytes={}",
        scene.vertices.len() / 3,
        std::mem::size_of_val(scene.vertices.as_slice())
    );
    Ok(())
}
