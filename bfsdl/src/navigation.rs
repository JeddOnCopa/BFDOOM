use crate::spatial::{Point, TILE};

const SIGHT_TILES: i32 = 5;
const SEARCH_TICKS: u16 = 150;
const CHASE_STEP: i16 = 8;
const SEARCH_STEP: i16 = 5;
const PATROL_STEP: i16 = 6;
const MAP_EDGE: usize = 48;
const MAP_CELLS: usize = MAP_EDGE * MAP_EDGE;

#[derive(Default, Debug, PartialEq, Eq)]
pub(super) enum Intent {
    #[default]
    Patrol,
    Alert,
    Chase,
    Recover,
    Search,
    Dead,
}

#[derive(Default)]
pub(super) struct Navigator {
    pub intent: Intent,
    last_seen: Option<Point>,
    unseen: u16,
    waypoint: Option<(Point, Option<Point>, u8)>,
    blocked: bool,
}

impl Navigator {
    pub fn mark_dead(&mut self) {
        if self.intent != Intent::Dead {
            *self = Self {
                intent: Intent::Dead,
                ..Self::default()
            };
        }
    }

    pub fn blocked(&mut self) {
        self.blocked = true;
    }

    pub fn alert(&mut self, source: Point) {
        self.intent = Intent::Alert;
        self.last_seen = Some(source);
        self.unseen = 0;
        self.waypoint = None;
    }

    pub fn destination(
        &mut self,
        position: Point,
        player: Point,
        patrol: Point,
        hp: u8,
        recovering: bool,
        clear: &impl Fn(i32, i32) -> bool,
        visible: bool,
    ) -> (Point, i16) {
        if hp == 0 {
            self.mark_dead();
            return (position, 0);
        }
        let dx = i64::from(position.x - player.x);
        let dy = i64::from(position.y - player.y);
        let sight = visible && dx * dx + dy * dy <= i64::from(SIGHT_TILES * TILE).pow(2);
        if sight {
            self.last_seen = Some(player);
            self.unseen = 0;
        } else {
            self.unseen = self.unseen.saturating_add(1);
            if self.unseen >= SEARCH_TICKS {
                self.last_seen = None;
            }
        }
        if recovering {
            self.intent = Intent::Recover;
            return (position, 0);
        }
        let (goal, step) = if sight {
            self.intent = Intent::Chase;
            (player, CHASE_STEP)
        } else if let Some(known) = self.last_seen {
            self.intent = Intent::Search;
            (known, SEARCH_STEP)
        } else {
            self.intent = Intent::Patrol;
            (patrol, PATROL_STEP)
        };
        if sight && dx * dx + dy * dy <= i64::from(TILE).pow(2) {
            return (position, 0);
        }
        let dest = if (sight && !self.blocked) || tile(position) == tile(goal) {
            self.waypoint = None;
            goal
        } else if let Some((target, waypoint, ttl)) =
            self.waypoint.filter(|(target, waypoint, ttl)| {
                tile(*target) == tile(goal)
                    && *ttl > 0
                    && waypoint.is_none_or(|point| {
                        point != position && clear(tile(point).0, tile(point).1)
                    })
            })
        {
            self.waypoint = Some((target, waypoint, ttl - 1));
            waypoint.unwrap_or(position)
        } else {
            let waypoint = next_cell(position, goal, clear);
            self.waypoint = Some((goal, waypoint, if waypoint.is_some() { 60 } else { 12 }));
            waypoint.unwrap_or(position)
        };
        self.blocked = self.waypoint.is_some();
        (dest, step)
    }
}

fn tile(point: Point) -> (i32, i32) {
    (point.x.div_euclid(TILE), point.y.div_euclid(TILE))
}

fn next_cell(start: Point, target: Point, clear: &impl Fn(i32, i32) -> bool) -> Option<Point> {
    let encode = |(x, y): (i32, i32)| {
        ((0..MAP_EDGE as i32).contains(&x) && (0..MAP_EDGE as i32).contains(&y))
            .then(|| y as usize * MAP_EDGE + x as usize)
    };
    let a = encode(tile(start))?;
    let b = encode(tile(target))?;
    let mut queue = [0u16; MAP_CELLS];
    let mut first = [u16::MAX; MAP_CELLS];
    first[a] = a as u16;
    queue[0] = a as u16;
    let (mut read, mut write) = (0, 1);
    while read < write {
        let here = usize::from(queue[read]);
        read += 1;
        if here == b {
            let next = usize::from(first[here]);
            return Some(Point {
                x: (next % MAP_EDGE) as i32 * TILE + TILE / 2,
                y: (next / MAP_EDGE) as i32 * TILE + TILE / 2,
            });
        }
        let x = (here % MAP_EDGE) as i32;
        let y = (here / MAP_EDGE) as i32;
        for (x, y) in [(x + 1, y), (x, y + 1), (x - 1, y), (x, y - 1)] {
            let Some(next) = encode((x, y)) else { continue };
            if first[next] == u16::MAX && clear(x, y) {
                first[next] = if here == a { next as u16 } else { first[here] };
                queue[write] = next as u16;
                write += 1;
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pursues_visible_player_and_searches_only_the_remembered_location() {
        let center = |x, y| Point {
            x: x * TILE + 128,
            y: y * TILE + 128,
        };
        let mut nav = Navigator::default();
        let start = center(1, 1);
        let seen = center(3, 1);
        let hidden = center(4, 1);
        let clear = |x, y| (0..5).contains(&x) && (0..5).contains(&y) && (x, y) != (2, 1);
        nav.alert(seen);
        assert_eq!(nav.intent, Intent::Alert);
        assert_eq!(
            nav.destination(start, seen, start, 2, false, &clear, true),
            (seen, CHASE_STEP)
        );
        assert_eq!(nav.intent, Intent::Chase);
        assert_eq!(
            nav.destination(start, hidden, start, 2, false, &clear, false),
            (center(1, 2), SEARCH_STEP)
        );
        assert_eq!(nav.intent, Intent::Search);
        assert_eq!(nav.last_seen, Some(seen));
        assert_eq!(
            nav.destination(start, seen, start, 2, true, &clear, true),
            (start, 0)
        );
        assert_eq!(nav.intent, Intent::Recover);
        for _ in 0..SEARCH_TICKS {
            nav.destination(start, hidden, start, 2, false, &clear, false);
        }
        assert_eq!(nav.intent, Intent::Patrol);
        assert_eq!(
            nav.destination(start, seen, start, 0, false, &clear, true),
            (start, 0)
        );
        assert_eq!(nav.intent, Intent::Dead);
    }
}
