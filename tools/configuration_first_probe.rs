//! Differential probe. Compile against both the approved and configurable cores.
use bfsdl::{
    native_core::{Input, Weapon},
    native_player::{JumpProfile, Player, PlayerInput},
    native_world::{Lab, TickInput},
    spatial::Point,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(configurable)]
    let config = bfsdl::movement_config::MovementConfig::load(
        std::env::args_os()
            .nth(1)
            .as_deref()
            .map(std::path::Path::new),
    )?;
    let spawn = Point { x: 128, y: 128 };
    let fresh = || {
        #[cfg(configurable)]
        return Player::with_movement(spawn, 0, JumpProfile::Ms550, 768, config).unwrap();
        #[cfg(not(configurable))]
        Player::new(spawn, 0, JumpProfile::Ms550, 768).unwrap()
    };
    for (name, ticks) in [
        ("walk", 600),
        ("sprint", 600),
        ("crouch", 600),
        ("slide", 14),
    ] {
        let mut player = fresh();
        for tick in 0..ticks {
            let input = PlayerInput {
                forward: true,
                sprint: name == "sprint" || (name == "slide" && tick == 0),
                crouch: name == "crouch" || (name == "slide" && tick > 0),
                ..PlayerInput::default()
            };
            let before = player.snapshot();
            let pose = player.step(input, Weapon::Pistol, |_| true);
            if name == "slide" && tick > 0 {
                println!("{name} {tick} {:?} {:?}", player.snapshot(), pose);
                if tick == 1 {
                    assert!(before.sprint && player.snapshot().slide > 0);
                }
            }
        }
        println!(
            "{name}: displacement_subunits={}",
            player.snapshot().position.x - spawn.x
        );
    }
    let mut player = fresh();
    for tick in 0..480 {
        if tick == 240 {
            player = fresh();
        }
        let phase = tick % 120;
        let input = PlayerInput {
            forward: phase < 100,
            right: (10..20).contains(&phase),
            sprint: (22..40).contains(&phase),
            crouch: (40..55).contains(&phase) || (90..95).contains(&phase),
            jump: phase == 70 || phase == 105,
            ads: (57..70).contains(&phase),
            guard: (92..98).contains(&phase),
            paused: (97..103).contains(&phase),
            yaw_delta: if (12..19).contains(&phase) || (30..35).contains(&phase) {
                7
            } else {
                0
            },
            pitch_delta: if phase == 56 { 2 } else { 0 },
            ..PlayerInput::default()
        };
        let pose = player.step(input, Weapon::Rifle, |body| {
            (64..=580).contains(&body.center.x) && (64..=410).contains(&body.center.y)
        });
        println!("player {tick} {:?} {:?}", player.snapshot(), pose);
    }
    for fps in [30, 60, 120] {
        #[cfg(configurable)]
        let mut lab = Lab::gunplay_with_movement(config)?;
        #[cfg(not(configurable))]
        let mut lab = Lab::gunplay()?;
        for tick in 0..860 {
            let state = lab.player();
            let yaw = if tick < 64 {
                let (_, _, body, _) = lab.actors().next().unwrap();
                (f64::from(body.center.y - state.position.y)
                    .atan2(f64::from(body.center.x - state.position.x))
                    * 256.0
                    / std::f64::consts::TAU)
                    .round() as i32 as u8
            } else {
                0
            };
            let mut events = Vec::new();
            lab.step(
                TickInput {
                    player: PlayerInput {
                        yaw_delta: yaw.wrapping_sub(state.yaw) as i8,
                        crouch: tick < 64 || (104..119).contains(&tick),
                        forward: (64..205).contains(&tick),
                        sprint: (64..104).contains(&tick),
                        ..PlayerInput::default()
                    },
                    combat: Input {
                        fire: (2..64).contains(&tick) || (112..135).contains(&tick),
                        reload: tick == 100,
                        select: (tick == 135).then_some(Weapon::Shotgun),
                        ..Input::default()
                    },
                    interact: tick >= 160,
                },
                |event| events.push(event),
            );
            for _ in 0..((tick + 1) * fps / 60 - tick * fps / 60) {
                std::hint::black_box(lab.snapshot());
            }
            println!(
                "lab {tick} {:?} {:?} {:?} {:?} {:?} {:?}",
                lab.player(),
                lab.outcome(),
                lab.combat().snapshot(),
                lab.stats(),
                lab.actors().collect::<Vec<_>>(),
                events
            );
        }
    }
    Ok(())
}
