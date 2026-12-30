use crate::spatial::{Point, TILE};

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
    pub config: crate::enemy_config::Config,
    last_seen: Option<Point>,
    unseen: u16,
    waypoint: Option<(Point, Option<Point>, u8)>,
    blocked: bool,
    stride_remainder: u16,
    pursuit_remainder: [f64; 2],
}

impl Navigator {
    pub fn mark_dead(&mut self) {
        if self.intent != Intent::Dead {
            *self = Self {
                intent: Intent::Dead,
                config: self.config,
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

    pub(super) fn pursuit(
        &mut self,
        position: Point,
        player: Point,
        visible: bool,
        clear: &impl Fn(i32, i32) -> bool,
    ) -> Option<Point> {
        if visible {
            self.last_seen = Some(player);
            self.unseen = 0;
            self.intent = Intent::Chase;
        } else {
            self.unseen = self.unseen.saturating_add(1);
            if self.unseen >= self.config.search_ticks || self.last_seen == Some(position) {
                self.last_seen = None;
                self.waypoint = None;
            }
            self.intent = if self.last_seen.is_some() {
                Intent::Search
            } else {
                Intent::Patrol
            };
        }
        let goal = self.last_seen?;
        Some(self.route(position, goal, clear, visible))
    }

    pub(super) fn relative_stride(&mut self, stalker_step: i16, percent: u16) -> i16 {
        let scaled = stalker_step as u16 * percent + self.stride_remainder;
        self.stride_remainder = scaled % 100;
        (scaled / 100) as i16
    }

    pub(super) fn pursuit_delta(&mut self, position: Point, goal: Point, speed: i16) -> [i16; 2] {
        let delta = [goal.x - position.x, goal.y - position.y];
        let distance = f64::from(delta[0]).hypot(f64::from(delta[1]));
        if distance <= f64::from(speed) {
            self.pursuit_remainder = [0.; 2];
            return delta.map(|axis| axis as i16);
        }
        if speed == 0 {
            return [0; 2];
        }
        std::array::from_fn(|axis| {
            let exact = f64::from(delta[axis]) * f64::from(speed) / distance
                + self.pursuit_remainder[axis];
            let step = exact as i16;
            self.pursuit_remainder[axis] = exact - f64::from(step);
            step
        })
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
        let sight = visible && dx * dx + dy * dy <= i64::from(self.config.detection_range).pow(2);
        if sight {
            self.last_seen = Some(player);
            self.unseen = 0;
        } else {
            self.unseen = self.unseen.saturating_add(1);
            if self.unseen >= self.config.search_ticks {
                self.last_seen = None;
            }
        }
        if recovering {
            self.intent = Intent::Recover;
            return (position, 0);
        }
        let (goal, step) = if sight {
            self.intent = Intent::Chase;
            (player, self.config.chase_step)
        } else if let Some(known) = self.last_seen {
            self.intent = Intent::Search;
            (known, self.config.search_step)
        } else {
            self.intent = Intent::Patrol;
            (patrol, self.config.patrol_step[0])
        };
        if sight && dx * dx + dy * dy <= i64::from(self.config.attack_range[0]).pow(2) {
            return (position, 0);
        }
        (self.route(position, goal, clear, sight), step)
    }

    fn route(
        &mut self,
        position: Point,
        goal: Point,
        clear: &impl Fn(i32, i32) -> bool,
        direct: bool,
    ) -> Point {
        let dest = if (direct && !self.blocked) || tile(position) == tile(goal) {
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
        dest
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
    fn compiler_stride_tracks_even_and_odd_stalker_profiles() {
        for step in [1, 7, 18, 23, 24] {
            let mut nav = Navigator::default();
            let distance: i32 = (0..60)
                .map(|_| i32::from(nav.relative_stride(step, 50)))
                .sum();
            assert_eq!(distance * 2, i32::from(step) * 60);
        }
    }

    #[test]
    fn compiler_acquires_searches_and_reacquires_without_omniscience() {
        let center = |x, y| Point { x: x * TILE + TILE / 2, y: y * TILE + TILE / 2 };
        let start = center(1, 1);
        let seen = center(3, 1);
        let hidden = center(3, 2);
        let open = |x, y| (1..=3).contains(&x) && (1..=2).contains(&y);
        let mut nav = Navigator::default();
        assert_eq!(nav.pursuit(start, hidden, false, &open), None);
        assert_eq!(nav.pursuit(start, seen, true, &open), Some(seen));
        assert_eq!(nav.intent, Intent::Chase);
        let wall = |x, y| open(x, y) && (x, y) != (2, 1);
        assert_eq!(nav.pursuit(start, hidden, false, &wall), Some(center(1, 2)));
        assert_eq!(nav.intent, Intent::Search);
        assert_eq!(nav.pursuit(center(1, 2), hidden, true, &wall), Some(center(2, 2)));
        assert_eq!(nav.intent, Intent::Chase);
    }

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
            (seen, 8)
        );
        assert_eq!(nav.intent, Intent::Chase);
        assert_eq!(
            nav.destination(start, hidden, start, 2, false, &clear, false),
            (center(1, 2), 5)
        );
        assert_eq!(nav.intent, Intent::Search);
        assert_eq!(nav.last_seen, Some(seen));
        assert_eq!(
            nav.destination(start, seen, start, 2, true, &clear, true),
            (start, 0)
        );
        assert_eq!(nav.intent, Intent::Recover);
        for _ in 0..150 {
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
