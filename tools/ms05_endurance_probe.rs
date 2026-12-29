use bfsdl::native_core::Weapon;
use bfsdl::native_world::{Lab, Outcome, TickInput, WorldEvent};
use std::time::Instant;

fn run(seconds: u64, fps: u64) -> (u64, u64, u64, u64, u64) {
    let new = || {
        let mut lab = Lab::compiler_lab(Default::default()).unwrap();
        lab.enable_regeneration(Default::default());
        lab
    };
    let mut lab = new();
    let (mut attempts, mut wins, mut losses, mut pauses, mut tick) = (0, 0, 0, 0, 0);
    for frame in 1..=seconds * fps {
        while tick < frame * 60 / fps {
            tick += 1;
            let local = lab.snapshot().combat.tick;
            if local == 5 {
                let mut paused = TickInput::default();
                paused.player.paused = true;
                lab.step(paused, |_| panic!("paused event"));
                assert_eq!(lab.snapshot().combat.tick, local);
                pauses += 1;
            }
            let mut input = TickInput::default();
            if attempts % 2 == 0 {
                input.combat.select = (local == 0).then_some(Weapon::Rifle);
                input.combat.fire = local < 99;
                input.player.forward = local >= 99;
            }
            lab.step(input, |event| match event {
                WorldEvent::Victory => wins += 1,
                WorldEvent::Defeat => losses += 1,
                _ => (),
            });
            if lab.outcome() != Outcome::Running {
                assert_eq!(wins + losses, attempts + 1);
                attempts += 1;
                lab = new();
            }
        }
    }
    (tick, wins, losses, pauses, lab.snapshot().combat.tick)
}

fn main() {
    for seconds in [60, 300, 900] {
        let start = Instant::now();
        let baseline = run(seconds, 60);
        for fps in [30, 120] {
            assert_eq!(run(seconds, fps), baseline);
        }
        println!(
            "{seconds}s virtuales: {baseline:?}, CPU wall 3 recorridos = {:.3} ms",
            start.elapsed().as_secs_f64() * 1000.
        );
    }
}
