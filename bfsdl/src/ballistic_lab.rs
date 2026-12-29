//! Headless repeatable study. The track is a lab input, not campaign AI.
use crate::{
    ballistic_config::{Config, Profile},
    ballistics::{ActorId, Contact, Health, Pool, Shot, Target, Volume, Weapon},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub shots: u32,
    pub hits: u32,
    pub damage_tenths: u32,
    pub kills: u32,
    pub first_kill_tick: Option<u64>,
    pub flight_ticks_sum: u64,
    pub reloads: u32,
    pub ammo_remaining: u16,
}

struct Replay {
    pool: Pool,
    profile: Profile,
    weapon: Weapon,
    distance: i32,
    tick: u64,
    ads: bool,
    lateral: i32,
    ready: u64,
    loaded: u16,
    reserve: u16,
    reloading: bool,
    health: Health,
    /// Emission tick by attack serial, bounded by the starting inventory.
    emitted: [u64; 90],
    report: Report,
}

impl Replay {
    fn new(config: Config, weapon: Weapon, distance: i32, ads: bool) -> Self {
        let mut study = Self {
            pool: Pool::new(64).expect("lab capacity"),
            profile: config.profile(weapon).expect("study weapon"),
            weapon,
            distance,
            tick: 0,
            ads,
            lateral: track(0),
            ready: 0,
            loaded: 0,
            reserve: 60,
            reloading: false,
            health: Health(20),
            emitted: [0; 90],
            report: Report::default(),
        };
        study.loaded = study.magazine_size();
        study
    }

    fn magazine_size(&self) -> u16 {
        if self.weapon == Weapon::Umbral {
            6
        } else {
            30
        }
    }

    fn reload_ticks(&self) -> u64 {
        match self.weapon {
            Weapon::Umbral => 45,
            Weapon::Estrato => 54,
            Weapon::Mp5 => 42,
            Weapon::Sima => unreachable!("Sima damage is pending"),
        }
    }

    fn tick(&mut self, barriers: &[Volume]) {
        let tick = self.tick;
        let y = track(tick);
        let stride = i32::from(self.profile.stride);
        self.lateral += (track(tick.saturating_sub(1)) - self.lateral).clamp(-stride, stride);
        let bounds = [
            (i64::from(self.distance - 30), i64::from(self.distance + 30)),
            (i64::from(y - 42), i64::from(y + 42)),
            (0, 200),
        ];
        let old_hits = self.report.hits;
        self.pool.tick(
            &[Target {
                id: ActorId(1),
                bounds,
                delta: [0, (track(tick + 1) - y) as i16, 0],
            }],
            barriers,
            |event| {
                if event.contact == Contact::Actor(ActorId(1)) {
                    self.report.hits += 1;
                    self.report.flight_ticks_sum += tick - self.emitted[event.shot.attack as usize];
                    self.report.damage_tenths += self.health.apply(event.shot.damage);
                    if self.health.0 == 0 {
                        self.report.kills += 1;
                        self.report.first_kill_tick.get_or_insert(tick);
                        self.health = Health(20);
                    }
                }
            },
        );
        if self.report.hits != old_hits {
            debug_assert!(self.report.hits <= self.report.shots);
        }

        if tick >= self.ready {
            if self.reloading {
                self.loaded = self.magazine_size().min(self.reserve);
                self.reserve -= self.loaded;
                self.reloading = false;
            }
            if self.loaded > 0 {
                // Both weapons use the same one-tick-old track estimate and extrapolator.
                let sample = tick.saturating_sub(1);
                let seen = track(sample);
                let direction = track(sample + 1) - seen;
                let speed = i32::from(self.profile.speed);
                let lead = seen + direction * ((self.distance + speed - 1) / speed + 1);
                let offset = [-7, 3, 8, -4, 1, -9, 5, 0][self.report.shots as usize % 8];
                let spread = if self.ads && tick >= u64::from(self.profile.ads_ticks) {
                    self.profile.ads_spread
                } else {
                    self.profile.hip_spread
                };
                let velocity = [
                    speed,
                    (lead - self.lateral) * speed / self.distance
                        + offset * i32::from(spread) / 128,
                    0,
                ];
                let attack = u64::from(self.report.shots);
                if self
                    .pool
                    .spawn(Shot {
                        owner: ActorId(0),
                        weapon: self.weapon,
                        attack,
                        origin: [0, self.lateral, 112],
                        velocity,
                        gravity: self.profile.gravity,
                        lifetime: self.profile.lifetime,
                        range: u32::from(self.profile.range),
                        damage: u32::from(self.profile.damage),
                    })
                    .is_ok()
                {
                    self.emitted[attack as usize] = tick;
                    self.loaded -= 1;
                    self.report.shots += 1;
                    self.ready = tick + u64::from(self.profile.cooldown);
                }
            } else if self.reserve > 0 {
                self.reloading = true;
                self.ready = tick + self.reload_ticks();
                self.report.reloads += 1;
            }
        }
        self.tick += 1;
        self.report.ammo_remaining = self.loaded + self.reserve;
    }

    fn report(&self) -> Report {
        self.report
    }
}

fn track(tick: u64) -> i32 {
    let part = (tick % 96) as i32;
    (if part <= 48 { part } else { 96 - part }) * 11 - 264
}

pub fn compare(config: Config, distance: i32, frames_per_second: u64, ads: bool) -> [Report; 2] {
    assert!((256..=6000).contains(&distance));
    assert!(matches!(frames_per_second, 30 | 60 | 120));
    [Weapon::Estrato, Weapon::Mp5].map(|weapon| {
        let mut study = Replay::new(config, weapon, distance, ads);
        let mut tick = 0;
        for frame in 1..=frames_per_second * 6 {
            while tick < frame * 60 / frames_per_second {
                study.tick(&[]);
                tick += 1;
            }
        }
        study.report()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weapon_reports_match_across_presentation_frequencies() {
        for distance in [512, 1024, 4096] {
            let reports = compare(Config::default(), distance, 60, false);
            assert_eq!(compare(Config::default(), distance, 30, false), reports);
            assert_eq!(compare(Config::default(), distance, 120, false), reports);
            assert!(reports[0].shots > 0 && reports[1].shots > 0);
        }
    }

    #[test]
    fn entire_flight_and_ammunition_trace_matches_at_every_presentation_rate() {
        let trace = |fps: u64| {
            let mut trial = Replay::new(Config::default(), Weapon::Mp5, 1024, true);
            let mut snapshots = Vec::new();
            for frame in 1..=fps * 6 {
                while trial.tick < frame * 60 / fps {
                    trial.tick(&[]);
                    snapshots.push((
                        trial.tick,
                        trial.lateral,
                        trial.health,
                        trial.loaded,
                        trial.reserve,
                        trial.ready,
                        trial.reloading,
                        trial.report(),
                        trial.pool.flights().to_vec(),
                    ));
                }
            }
            snapshots
        };
        let reference = trace(60);
        assert_eq!(trace(30), reference);
        assert_eq!(trace(120), reference);
    }

    #[test]
    fn tracking_advantage_does_not_assume_an_elimination_advantage() {
        let [rifle, mp5] = compare(Config::default(), 1024, 60, false);
        assert!(mp5.hits * rifle.shots > rifle.hits * mp5.shots);
        assert!(rifle.kills > mp5.kills);
        let [rifle_ads, mp5_ads] = compare(Config::default(), 4096, 60, true);
        assert!(rifle_ads.hits > mp5_ads.hits);
    }

    #[test]
    fn barriers_block_hits_without_refunding_shots() {
        let mut trial = Replay::new(Config::default(), Weapon::Estrato, 512, false);
        for _ in 0..120 {
            trial.tick(&[[(200, 220), (-1000, 1000), (0, 200)]]);
        }
        let report = trial.report();
        assert_eq!(report.shots, 20);
        assert_eq!(report.hits, 0);
        assert_eq!(report.ammo_remaining, 70);
    }
}
