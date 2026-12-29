//! Pose jerárquica de piezas mecánicas. Cada vértice tiene una influencia rígida.
const MAX_BONES: usize = 64;
const CLIPS: usize = 9;
type Mat = [[f32; 4]; 3];
const IDENTITY: Mat = [[1., 0., 0., 0.], [0., 1., 0., 0.], [0., 0., 1., 0.]];

#[derive(Clone, Copy)]
struct Trs {
    t: [f32; 3],
    q: [f32; 4],
    s: [f32; 3],
}
impl Trs {
    fn mix(self, other: Self, p: f32) -> Self {
        let sign = if self.q.iter().zip(other.q).map(|(x, y)| x * y).sum::<f32>() < 0. {
            -1.
        } else {
            1.
        };
        let q = std::array::from_fn::<_, 4, _>(|i| self.q[i] + (other.q[i] * sign - self.q[i]) * p);
        let norm = q.iter().map(|v| v * v).sum::<f32>().sqrt().recip();
        Self {
            t: std::array::from_fn(|i| self.t[i] + (other.t[i] - self.t[i]) * p),
            q: q.map(|v| v * norm),
            s: std::array::from_fn(|i| self.s[i] + (other.s[i] - self.s[i]) * p),
        }
    }

    fn matrix(self) -> Mat {
        let [w, x, y, z] = self.q;
        let rotation = [
            [
                1. - 2. * (y * y + z * z),
                2. * (x * y - z * w),
                2. * (x * z + y * w),
            ],
            [
                2. * (x * y + z * w),
                1. - 2. * (x * x + z * z),
                2. * (y * z - x * w),
            ],
            [
                2. * (x * z - y * w),
                2. * (y * z + x * w),
                1. - 2. * (x * x + y * y),
            ],
        ];
        std::array::from_fn(|r| {
            [
                rotation[r][0] * self.s[0],
                rotation[r][1] * self.s[1],
                rotation[r][2] * self.s[2],
                self.t[r],
            ]
        })
    }
}
fn compose(a: Mat, b: Mat) -> Mat {
    std::array::from_fn(|r| {
        std::array::from_fn(|c| {
            a[r][0] * b[0][c]
                + a[r][1] * b[1][c]
                + a[r][2] * b[2][c]
                + if c == 3 { a[r][3] } else { 0. }
        })
    })
}
fn transform(m: Mat, p: [f32; 3]) -> [f32; 3] {
    m.map(|row| row[0] * p[0] + row[1] * p[1] + row[2] * p[2] + row[3])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Clip {
    Idle,
    Patrol,
    Move,
    Alert,
    Chase,
    Search,
    Attack,
    Hurt,
    Dead,
}

impl Clip {
    pub(crate) const ALL: [Self; 9] = [
        Self::Idle,
        Self::Patrol,
        Self::Move,
        Self::Alert,
        Self::Chase,
        Self::Search,
        Self::Attack,
        Self::Hurt,
        Self::Dead,
    ];
    pub(crate) const NAMES: [&'static str; 9] = [
        "idle", "patrol", "move", "alert", "chase", "search", "attack", "hurt", "dead",
    ];
}

pub(crate) struct Rig<'a> {
    parents: &'a [u8],
    weights: &'a [u8],
    anchors: [u8; 2],
    inverse: Vec<Mat>,
    poses: Vec<Trs>,
}
pub(crate) struct Palette {
    skin: [Mat; MAX_BONES],
    pub(crate) hands: [[f32; 3]; 2],
}
impl Rig<'_> {
    pub(crate) fn vertices(&self) -> usize {
        self.weights.len()
    }
    fn local(&self, joint: usize, clip: Clip, phase: f32) -> Trs {
        let phase = phase.clamp(0., 1.) * 2.;
        let frame = (phase.floor() as usize).min(1);
        let start = (clip as usize * 3 + frame) * self.parents.len() + joint;
        self.poses[start].mix(self.poses[start + self.parents.len()], phase - frame as f32)
    }
    pub(crate) fn palette(
        &self,
        current: (Clip, f32),
        previous: (Clip, f32),
        transition: f32,
    ) -> Palette {
        let mut world = [IDENTITY; MAX_BONES];
        let mut skin = [IDENTITY; MAX_BONES];
        for (i, &parent) in self.parents.iter().enumerate() {
            let local = self.local(i, current.0, current.1);
            let local = if transition < 1. {
                self.local(i, previous.0, previous.1).mix(local, transition)
            } else {
                local
            };
            let matrix = local.matrix();
            world[i] = if parent == 255 {
                matrix
            } else {
                compose(world[parent as usize], matrix)
            };
            skin[i] = compose(world[i], self.inverse[i]);
        }
        Palette {
            skin,
            hands: self.anchors.map(|a| transform(world[a as usize], [0.; 3])),
        }
    }
    pub(crate) fn skin(&self, palette: &Palette, index: usize, rest: [f32; 3]) -> [f32; 3] {
        transform(palette.skin[self.weights[index] as usize], rest)
    }
}

fn take<'a>(input: &mut &'a [u8], len: usize) -> Result<&'a [u8], &'static str> {
    let Some((head, tail)) = input.split_at_checked(len) else {
        return Err("AWS1: recurso truncado");
    };
    *input = tail;
    Ok(head)
}
fn floats<const N: usize>(input: &mut &[u8]) -> Result<[f32; N], &'static str> {
    let bytes = take(input, N * 4)?;
    let value =
        std::array::from_fn(|i| f32::from_le_bytes(bytes[4 * i..4 * i + 4].try_into().unwrap()));
    if value.iter().any(|v| !v.is_finite()) {
        return Err("AWS1: transformación no finita");
    }
    Ok(value)
}
fn parse(mut input: &[u8]) -> Result<Vec<Rig<'_>>, &'static str> {
    if take(&mut input, 4)? != b"AWS1" {
        return Err("AWS1: versión inválida");
    }
    let mut rigs = Vec::with_capacity(4);
    for _ in 0..4 {
        let head = take(&mut input, 8)?;
        let count = head[0] as usize;
        let anchors = [head[1], head[2]];
        let count_vertices = u32::from_le_bytes(head[4..8].try_into().unwrap()) as usize;
        if !(1..=MAX_BONES).contains(&count)
            || head[3] as usize != CLIPS
            || anchors[0] == anchors[1]
            || anchors.iter().any(|a| *a as usize >= count)
            || !(3..=16000).contains(&count_vertices)
            || count_vertices % 3 != 0
        {
            return Err("AWS1: cabecera de rig inválida");
        }
        let parents = take(&mut input, count)?;
        if parents[0] != 255
            || parents
                .iter()
                .enumerate()
                .skip(1)
                .any(|(i, &p)| p as usize >= i)
        {
            return Err("AWS1: jerarquía inválida");
        }
        let weights = take(&mut input, count_vertices)?;
        if weights.iter().any(|w| *w as usize >= count) {
            return Err("AWS1: influencia fuera del esqueleto");
        }
        let mut inverse = Vec::with_capacity(count);
        for _ in 0..count {
            inverse.push([
                floats(&mut input)?,
                floats(&mut input)?,
                floats(&mut input)?,
            ]);
        }
        let mut poses = Vec::with_capacity(CLIPS * 3 * count);
        for _ in 0..CLIPS * 3 * count {
            let t = floats(&mut input)?;
            let q: [f32; 4] = floats(&mut input)?;
            let s: [f32; 3] = floats(&mut input)?;
            if s.iter().any(|v| *v <= 0. || *v > 8.)
                || (q.iter().map(|v| v * v).sum::<f32>() - 1.).abs() > 0.005
            {
                return Err("AWS1: rotación o escala inválida");
            }
            poses.push(Trs { t, q, s });
        }
        let rig = Rig {
            parents,
            weights,
            anchors,
            inverse,
            poses,
        };
        let bind = rig.palette((Clip::Idle, 0.), (Clip::Idle, 0.), 1.);
        if bind.skin[..count].iter().any(|m| {
            m.iter()
                .flatten()
                .zip(IDENTITY.iter().flatten())
                .any(|(v, n)| (v - n).abs() > 0.003)
        }) {
            return Err("AWS1: bind inversa incoherente");
        }
        rigs.push(rig);
    }
    if !input.is_empty() {
        return Err("AWS1: datos sobrantes");
    }
    Ok(rigs)
}

pub(crate) fn rigs() -> Result<&'static [Rig<'static>], &'static str> {
    static CACHE: std::sync::OnceLock<Result<Vec<Rig<'static>>, &'static str>> =
        std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| parse(include_bytes!("../assets/gpu/enemy-rigs.aws")))
        .as_deref()
        .map_err(|e| *e)
}

#[derive(Clone, Copy)]
pub(crate) struct Track {
    current: Clip,
    phase: f32,
    previous: (Clip, f32),
    entered: u64,
}
impl Default for Track {
    fn default() -> Self {
        Self {
            current: Clip::Idle,
            phase: 0.,
            previous: (Clip::Idle, 0.),
            entered: 0,
        }
    }
}
impl Track {
    pub(crate) fn evaluate(
        &mut self,
        next: Clip,
        tick: u64,
        travelled: f32,
        rig: &Rig,
        config: crate::identity_config::Animation,
    ) -> Palette {
        if self.current != Clip::Dead && self.current != next {
            self.previous = (self.current, self.phase);
            self.current = next;
            self.entered = tick;
        }
        let elapsed = tick.saturating_sub(self.entered) as f32;
        let age = elapsed * config.playback;
        let wrap = |phase: f32, looping: bool| {
            if looping {
                phase.fract()
            } else {
                phase.min(1.)
            }
        };
        self.phase = match self.current {
            Clip::Idle => wrap(age / f32::from(config.idle_ticks), config.loop_idle),
            Clip::Patrol | Clip::Move | Clip::Chase | Clip::Search => wrap(
                travelled * config.locomotion * config.playback,
                config.loop_locomotion,
            ),
            Clip::Attack => (age / 10.).min(1.),
            Clip::Hurt => (age / f32::from(config.reaction_ticks)).min(1.),
            Clip::Alert => (age / 10.).min(1.),
            Clip::Dead => (age / f32::from(config.defeat_ticks)).min(1.),
        };
        let transition = if matches!(self.current, Clip::Attack | Clip::Dead) {
            1.
        } else {
            (elapsed / f32::from(config.transition_ticks)).min(1.)
        };
        rig.palette((self.current, self.phase), self.previous, transition)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn skeletal_resource_and_hands_follow_independent_clips() {
        let all = rigs().unwrap();
        assert_eq!(all.len(), 4);
        assert!(parse(b"AWS1").is_err());
        for rig in all {
            let bind = rig.palette((Clip::Idle, 0.), (Clip::Idle, 0.), 1.);
            assert!(rig
                .skin(&bind, 0, [0.1, 0.2, 0.3])
                .iter()
                .zip([0.1, 0.2, 0.3])
                .all(|(a, b)| (a - b).abs() < 0.003));
            let attack = rig.palette((Clip::Attack, 0.), (Clip::Idle, 0.), 1.);
            assert_ne!(bind.hands, attack.hands);
            let mut a = Track::default();
            let mut b = Track::default();
            a.evaluate(Clip::Dead, 4, 0., rig, Default::default());
            let dead = a.evaluate(Clip::Patrol, 40, 2., rig, Default::default());
            let alive = b.evaluate(Clip::Idle, 40, 0., rig, Default::default());
            assert_eq!(a.current, Clip::Dead);
            assert_ne!(dead.hands, alive.hands);
        }
    }
}
