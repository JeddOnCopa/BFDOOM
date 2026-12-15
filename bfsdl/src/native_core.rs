//! Deterministic combat slice. The caller supplies an already resolved spatial hit.

pub const TICKS_PER_SECOND: u32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weapon {
    Pistol,
    Shotgun,
    Knife,
    Rifle,
}

impl Weapon {
    // Magazine capacity, reload ticks, cooldown ticks.
    fn timing(self) -> (u8, u8, u8) {
        match self {
            Self::Pistol => (6, 45, 12),
            Self::Shotgun => (2, 60, 30),
            Self::Knife => (0, 0, 18),
            Self::Rifle => (30, 54, 6),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityId(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeBand {
    Near,
    Middle,
    Far,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hit {
    pub target: EntityId,
    pub band: RangeBand,
}

/// World-space eye and orientation. Position is in 1/256-cell units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    pub eye: [i32; 3],
    pub yaw: u8,
    pub pitch: u8,
}

/// Uses the same accepted hit volumes, fixed-point intersection and obstacle
/// precedence as the historical host, with typed bodies in place of a BFN tape.
pub fn resolve_hit(
    weapon: Weapon,
    aim: Aim,
    offsets: (i16, i16),
    bodies: impl IntoIterator<Item = (u8, crate::spatial::Body)>,
    obstacles: impl IntoIterator<Item = [(i64, i64); 3]>,
) -> Option<Hit> {
    use crate::spatial_protocol::{
        attack_endpoint, native_distance_band, native_range, silhouette_volumes,
    };
    let slot = match weapon {
        Weapon::Pistol => 0,
        Weapon::Shotgun => 1,
        Weapon::Knife => 2,
        Weapon::Rifle => 3,
    };
    let end = attack_endpoint(
        aim.eye,
        (aim.yaw, aim.pitch),
        native_range(slot),
        (i32::from(offsets.0), i32::from(offsets.1)),
    );
    let volumes = bodies
        .into_iter()
        .flat_map(|(id, body)| silhouette_volumes(body).map(|volume| (id, volume)));
    let (id, distance) = crate::spatial::query_volume_entry(aim.eye, end, volumes, obstacles)?;
    let band = match native_distance_band(slot, distance) {
        0 => RangeBand::Near,
        1 => RangeBand::Middle,
        _ => RangeBand::Far,
    };
    Some(Hit {
        target: EntityId(usize::from(id)),
        band,
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Input {
    pub fire: bool,
    pub reload: bool,
    pub paused: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponState {
    pub weapon: Weapon,
    pub magazine: u8,
    pub reserve: u8,
    pub cooldown: u8,
    pub reload_remaining: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub tick: u64,
    pub health: u8,
    pub magazine: u8,
    pub reserve: u8,
    pub reloading: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    ReloadStarted,
    ReloadCompleted { rounds: u8 },
    DryFire,
    Attack { weapon: Weapon },
    Damage { target: EntityId, amount: u8 },
    Killed { target: EntityId },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divergence {
    pub input: Input,
    pub expected: Snapshot,
    pub actual: Snapshot,
}

pub fn compare(input: Input, expected: Snapshot, actual: Snapshot) -> Result<(), Divergence> {
    if actual == expected {
        Ok(())
    } else {
        Err(Divergence {
            input,
            expected,
            actual,
        })
    }
}

#[derive(Clone, Copy)]
struct Target {
    health: u8,
    rifle_residue: u8,
}

pub struct CombatCore<const N: usize> {
    tick: u64,
    health: u8,
    weapon: WeaponState,
    targets: [Target; N],
}

impl<const N: usize> CombatCore<N> {
    pub fn new(
        health: u8,
        weapon: Weapon,
        magazine: u8,
        reserve: u8,
        targets: [u8; N],
    ) -> Result<Self, &'static str> {
        if magazine > weapon.timing().0 || (weapon == Weapon::Knife && reserve != 0) {
            return Err("invalid ammunition at combat initialization");
        }
        Ok(Self {
            tick: 0,
            health,
            weapon: WeaponState {
                weapon,
                magazine,
                reserve,
                cooldown: 0,
                reload_remaining: 0,
            },
            targets: targets.map(|health| Target {
                health,
                rifle_residue: 0,
            }),
        })
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            tick: self.tick,
            health: self.health,
            magazine: self.weapon.magazine,
            reserve: self.weapon.reserve,
            reloading: self.weapon.reload_remaining != 0,
        }
    }

    pub fn target_health(&self, id: EntityId) -> Option<u8> {
        self.targets.get(id.0).map(|target| target.health)
    }

    pub fn step(
        &mut self,
        input: Input,
        aim: impl FnOnce() -> Option<Hit>,
        mut emit: impl FnMut(Event),
    ) {
        if input.paused || self.health == 0 {
            return;
        }
        self.tick += 1;
        let state = &mut self.weapon;
        let (capacity, delay, cadence) = state.weapon.timing();
        state.cooldown = state.cooldown.saturating_sub(1);
        if state.reload_remaining > 0 {
            state.reload_remaining -= 1;
            if state.reload_remaining == 0 {
                let rounds = (capacity - state.magazine).min(state.reserve);
                state.magazine += rounds;
                state.reserve -= rounds;
                emit(Event::ReloadCompleted { rounds });
            }
        }
        if input.reload
            && state.reload_remaining == 0
            && state.magazine < capacity
            && state.reserve > 0
        {
            state.reload_remaining = delay;
            emit(Event::ReloadStarted);
        }
        if !input.fire || state.reload_remaining != 0 || state.cooldown != 0 {
            return;
        }
        state.cooldown = cadence;
        let weapon = state.weapon;
        if weapon != Weapon::Knife {
            if state.magazine == 0 {
                emit(Event::DryFire);
                return;
            }
            state.magazine -= 1;
        }
        emit(Event::Attack { weapon });
        let Some(hit) = aim() else { return };
        let Some(target) = self
            .targets
            .get_mut(hit.target.0)
            .filter(|target| target.health != 0)
        else {
            return;
        };
        let damage = match weapon {
            Weapon::Pistol => 1,
            Weapon::Shotgun => match hit.band {
                RangeBand::Near => 3,
                RangeBand::Middle => 2,
                RangeBand::Far => 1,
            },
            Weapon::Knife => 2,
            Weapon::Rifle => {
                // One whole point plus 1/40 per valid hit on this target.
                target.rifle_residue += 1;
                let carry = target.rifle_residue / 40;
                target.rifle_residue %= 40;
                1 + carry
            }
        };
        let amount = damage.min(target.health);
        target.health -= amount;
        emit(Event::Damage {
            target: hit.target,
            amount,
        });
        if target.health == 0 {
            emit(Event::Killed { target: hit.target });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_spatial_shot_respects_range_and_occlusion_without_bfn() {
        use crate::spatial::{Body, Point, TILE};
        let aim = Aim {
            eye: [0, TILE, 128],
            yaw: 0,
            pitch: 8,
        };
        let body = |cells| Body {
            center: Point {
                x: cells * TILE,
                y: TILE,
            },
            half_width: 48,
            height: 200,
        };
        let wall = [(256, 512), (0, 512), (0, 256)];
        let exposed = resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(4))], []);
        assert_eq!(
            exposed,
            Some(Hit {
                target: EntityId(0),
                band: RangeBand::Middle
            })
        );
        assert_eq!(
            resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(4))], [wall]),
            None
        );
        assert_eq!(
            resolve_hit(Weapon::Shotgun, aim, (0, 0), [(0, body(8))], []),
            None
        );
    }

    #[test]
    fn partial_reload_conserves_ammo_and_paused_ticks_do_not_advance() {
        let mut core = CombatCore::new(5, Weapon::Pistol, 3, 2, []).unwrap();
        let mut events = Vec::new();
        let reload = Input {
            reload: true,
            fire: true,
            paused: false,
        };
        core.step(
            reload,
            || panic!("cannot aim during reload"),
            |event| events.push(event),
        );
        assert_eq!(events, [Event::ReloadStarted]);
        core.step(
            Input {
                paused: true,
                ..reload
            },
            || None,
            |_| {},
        );
        for _ in 0..44 {
            core.step(Input::default(), || None, |_| {});
        }
        assert_eq!(core.snapshot().tick, 45);
        assert!(core.snapshot().reloading);
        core.step(Input::default(), || None, |event| events.push(event));
        assert_eq!(events.last(), Some(&Event::ReloadCompleted { rounds: 2 }));
        assert_eq!((core.snapshot().magazine, core.snapshot().reserve), (5, 0));
    }

    #[test]
    fn rifle_carries_exactly_one_extra_point_per_forty_hits_per_target() {
        let mut core = CombatCore::new(5, Weapon::Rifle, 30, 60, [60, 60]).unwrap();
        let mut hits = [0, 0];
        for i in 0..81 {
            let id = EntityId(usize::from(i % 2 != 0));
            if core.snapshot().magazine == 0 {
                core.step(
                    Input {
                        reload: true,
                        ..Input::default()
                    },
                    || None,
                    |_| {},
                );
                for _ in 0..54 {
                    core.step(Input::default(), || None, |_| {});
                }
            }
            core.step(
                Input {
                    fire: true,
                    ..Input::default()
                },
                || {
                    Some(Hit {
                        target: id,
                        band: RangeBand::Near,
                    })
                },
                |event| {
                    if let Event::Damage { target, amount } = event {
                        hits[target.0] += amount;
                    }
                },
            );
            if i == 78 {
                assert_eq!(hits, [41, 39]);
            }
            for _ in 0..5 {
                core.step(Input::default(), || None, |_| {});
            }
        }
        assert_eq!(hits, [42, 41]);
        assert_eq!(core.target_health(EntityId(0)), Some(18));
        let reset = CombatCore::new(5, Weapon::Rifle, 30, 60, [60, 60]).unwrap();
        assert_eq!(reset.targets.map(|target| target.rifle_residue), [0, 0]);
    }
}
