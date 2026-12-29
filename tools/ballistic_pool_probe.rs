use bfsdl::ballistics::{ActorId, Pool, Shot, Target, Weapon};
use std::{hint::black_box, time::Instant};

fn main() {
    let obstacles = [[(9000, 9100), (-512, 512), (0, 200)]; 32];
    let targets = [Target {
        id: ActorId(1),
        bounds: [(11000, 11200), (-20, 20), (0, 200)],
        delta: [0, 5, 0],
    }; 4];
    println!("projectiles,rep,create_ns,flight_tick_ns");
    for count in [16, 64, 256, 1024] {
        let mut pool = Pool::new(count).unwrap();
        for rep in 0..6 {
            let mut spawn_ns = 0;
            let mut flight_ns = 0;
            for iteration in 0..100 {
                let start = Instant::now();
                for _ in 0..count {
                    black_box(
                        pool.spawn(Shot {
                            owner: ActorId(0),
                            weapon: Weapon::Estrato,
                            attack: iteration,
                            origin: [0, 0, 112],
                            velocity: [192, 0, 0],
                            gravity: 0,
                            lifetime: 4,
                            range: 6200,
                            damage: 25,
                        })
                        .unwrap(),
                    );
                }
                spawn_ns += start.elapsed().as_nanos();
                let start = Instant::now();
                for _ in 0..4 {
                    pool.tick(black_box(&targets), black_box(&obstacles), |v| {
                        black_box(v);
                    });
                }
                flight_ns += start.elapsed().as_nanos();
                assert!(pool.flights().is_empty());
            }
            if rep != 0 {
                println!("{count},{rep},{},{}", spawn_ns / 100, flight_ns / 400);
            }
        }
    }
}
