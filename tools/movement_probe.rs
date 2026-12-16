//! Standalone open-floor probe for editable native movement profiles.
use bfsdl::movement::Movement;
use bfsdl::native_core::Weapon;
use bfsdl::native_player::{JumpProfile, Player, PlayerInput};
use bfsdl::spatial::Point;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args_os().nth(1).map(PathBuf::from);
    let movement = Movement::load(path.as_deref())?;
    println!("{movement}");
    let start = Point { x: 128, y: 128 };
    let run = |seconds: u32, sprint: bool| {
        let mut player =
            Player::with_movement(start, 0, JumpProfile::Ms550, 768, movement).unwrap();
        for _ in 0..seconds * 60 {
            player.step(
                PlayerInput {
                    forward: true,
                    sprint,
                    ..PlayerInput::default()
                },
                Weapon::Pistol,
                |_| true,
            );
        }
        player
    };
    let walk = run(10, false);
    println!(
        "walk_10s_tiles={}",
        f64::from(walk.snapshot().position.x - start.x) / 256.0
    );
    let mut player = run(1, true);
    let before = player.snapshot().position.x;
    println!("sprint_1s_tiles={}", f64::from(before - start.x) / 256.0);
    println!(
        "sprint_6s_tiles={}",
        f64::from(run(6, true).snapshot().position.x - start.x) / 256.0
    );
    let mut ticks = 0;
    loop {
        player.step(
            PlayerInput {
                crouch: true,
                ..PlayerInput::default()
            },
            Weapon::Pistol,
            |_| true,
        );
        ticks += 1;
        if player.snapshot().slide == 0 {
            break;
        }
    }
    println!(
        "slide_ticks={ticks} slide_tiles={}",
        f64::from(player.snapshot().position.x - before) / 256.0
    );
    Ok(())
}
