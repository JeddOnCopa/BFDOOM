//! BFN v1 descriptor and borrowed snapshots from the authoritative tape.

const FIELDS: usize = 26;
const ACTOR_FIELDS: usize = 6;
pub const MAX_ACTORS: usize = 4;
const ENTRY: usize = 6;

#[derive(Debug)]
pub struct Layout {
    width: usize,
    height: usize,
    levels: u8,
    fields: [usize; FIELDS],
    actors: [[usize; ACTOR_FIELDS]; MAX_ACTORS],
    count: usize,
    rifle: Option<[usize; 2]>,
    vertical: Option<[usize; 2]>,
}

#[derive(Clone, Copy, Default)]
pub struct Actor {
    pub x: u8,
    pub y: u8,
    pub hp: u8,
    pub kind: u8,
    pub phase: u8,
    pub timer: u8,
}

pub(crate) enum Terrain<'a> {
    Historical(&'a Layout, &'a [u8]),
    Native(&'a crate::native_map::Map, &'a [bool]),
}

pub struct World<'a> {
    pub(crate) terrain: Terrain<'a>,
    pub x: u16,
    pub y: u16,
    pub yaw: u8,
    pub eye: u8,
    pub pitch: u8,
    pub height: u8,
    pub vertical_position: u16,
    pub vertical_velocity: i16,
    pub precise_vertical: bool,
    pub tick: u16,
    pub hud: [u8; 12],
    pub flash: u8,
    pub swing: u8,
    pub bob: u8,
    pub switching: u8,
    pub guard_impact: u8,
    pub actors: [Actor; MAX_ACTORS],
}

impl Layout {
    pub fn decode(bytes: &[u8], tape: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 8 || !matches!(&bytes[..4], b"BFN\x01" | b"BFN\x02" | b"BFN\x03") {
            return Err("Native requires a BFN v1, v2 or v3 Brainfuck artifact");
        }
        let (width, height, count) = (
            usize::from(bytes[4]),
            usize::from(bytes[5]),
            usize::from(bytes[6]),
        );
        let levels = bytes[7];
        let vertical = bytes[3] == 3;
        let base_len = 8 + 2 * (FIELDS + count * ACTOR_FIELDS);
        let extended = bytes[3] == 2 || (vertical && bytes.len() == base_len + 8);
        if !(4..=48).contains(&width)
            || !(4..=48).contains(&height)
            || count > MAX_ACTORS
            || levels == 0
            || bytes.len() != base_len + 4 * (usize::from(extended) + usize::from(vertical))
        {
            return Err("invalid BFN dimensions or descriptor length");
        }
        let mut fields = [0; FIELDS];
        let mut actors = [[0; ACTOR_FIELDS]; MAX_ACTORS];
        let mut rifle = [0; 2];
        let mut vertical_addresses = [0; 2];
        for (address, pair) in fields
            .iter_mut()
            .chain(actors[..count].iter_mut().flatten())
            .chain(
                vertical_addresses
                    .iter_mut()
                    .take(if vertical { 2 } else { 0 }),
            )
            .chain(rifle.iter_mut().take(if extended { 2 } else { 0 }))
            .zip(bytes[8..].chunks_exact(2))
        {
            *address = usize::from(u16::from_le_bytes([pair[0], pair[1]]));
            if *address >= tape.len() {
                return Err("BFN field index outside tape");
            }
        }
        if [1, 2, 25]
            .into_iter()
            .any(|index| fields[index] + 1 >= tape.len())
            || fields[0] + ENTRY * ((height - 1) * (width + 1) + width - 1) + 1 >= tape.len()
        {
            return Err("BFN span outside tape");
        }
        let layout = Self {
            width,
            height,
            levels,
            fields,
            actors,
            count,
            rifle: extended.then_some(rifle),
            vertical: vertical.then_some(vertical_addresses),
        };
        layout.snapshot(tape)?;
        Ok(layout)
    }

    pub fn snapshot<'a>(&'a self, tape: &'a [u8]) -> Result<World<'a>, &'static str> {
        if tape.len()
            <= self.fields[0] + ENTRY * ((self.height - 1) * (self.width + 1) + self.width - 1) + 1
            || self
                .fields
                .iter()
                .chain(self.actors[..self.count].iter().flatten())
                .chain(self.rifle.iter().flatten())
                .any(|&at| at >= tape.len())
            || self
                .vertical
                .iter()
                .flatten()
                .any(|&at| at + 1 >= tape.len())
            || [1, 2, 25]
                .into_iter()
                .any(|index| self.fields[index] + 1 >= tape.len())
        {
            return Err("BFN tape no longer contains all described regions");
        }
        let get = |index: usize| tape[self.fields[index]];
        let word = |index: usize| u16::from_le_bytes([get(index), tape[self.fields[index] + 1]]);
        let [rifle_mag, rifle_reserve] = self
            .rifle
            .map_or([0, 0], |fields| fields.map(|at| tape[at]));
        let (vertical_position, vertical_velocity) =
            self.vertical
                .map_or((u16::from(get(6)) * 16, 0), |[z, velocity]| {
                    (
                        u16::from_le_bytes([tape[z], tape[z + 1]]),
                        i16::from_le_bytes([tape[velocity], tape[velocity + 1]]),
                    )
                });
        let (x, y, weapon) = (word(1), word(2), get(8));
        if !(16..((self.width - 1) as u16 * 16)).contains(&x)
            || !(16..((self.height - 1) as u16 * 16)).contains(&y)
            || get(4) > 48
            || get(5) > 16
            || get(6) > 48
            || vertical_position > 48 * 16
            || (self.vertical.is_some() && (vertical_position + 8) / 16 != u16::from(get(6)))
            || get(7) > 5
            || weapon > if self.rifle.is_some() { 3 } else { 2 }
            || rifle_mag > 30
            || rifle_reserve > 99
            || [9, 10, 11].into_iter().any(|index| get(index) > 1)
            || !(1..=self.levels).contains(&get(13))
            || usize::from(get(14)) > self.count
            || get(15) > 6
            || get(16) > 99
            || get(17) > 2
            || get(18) > 99
            || get(21) > 5
        {
            return Err("invalid BFN gameplay state");
        }
        let mut actors = [Actor::default(); MAX_ACTORS];
        for (actor, indices) in actors.iter_mut().zip(&self.actors[..self.count]) {
            let [x, y, hp, kind, phase, timer] = indices.map(|at| tape[at]);
            if (hp != 0 || timer != 0)
                && (x == 0
                    || y == 0
                    || usize::from(x) >= self.width - 1
                    || usize::from(y) >= self.height - 1
                    || hp > 12
                    || !b"ESTZ".contains(&kind)
                    || phase > 4)
            {
                return Err("invalid BFN actor");
            }
            *actor = Actor {
                x,
                y,
                hp,
                kind,
                phase,
                timer,
            };
        }
        let (mag, reserve) = match weapon {
            0 => (get(15), get(16)),
            1 => (get(17), get(18)),
            3 => (rifle_mag, rifle_reserve),
            _ => (0, 0),
        };
        let hud = [
            get(7),
            weapon,
            get(9),
            get(10),
            get(11),
            get(12),
            get(5),
            get(13),
            get(14),
            mag,
            reserve,
            get(21),
        ];
        let world = World {
            terrain: Terrain::Historical(self, tape),
            x,
            y,
            yaw: get(3),
            eye: get(4),
            pitch: get(5),
            height: get(6),
            vertical_position,
            vertical_velocity,
            precise_vertical: self.vertical.is_some(),
            tick: word(25),
            hud,
            flash: get(19),
            swing: get(20),
            bob: get(22),
            switching: get(23),
            guard_impact: get(24),
            actors,
        };
        for y in 0..self.height {
            for x in 0..self.width {
                let material = world.tile(x as i32, y as i32);
                if !b"\0#DXACGHK".contains(&material)
                    || ((x == 0 || y == 0 || x + 1 == self.width || y + 1 == self.height)
                        && material != b'#')
                {
                    return Err("invalid BFN terrain or open perimeter");
                }
            }
        }
        Ok(world)
    }
}

impl World<'_> {
    pub fn spatial_eye(&self) -> u16 {
        u16::from(self.eye.saturating_sub(self.height)) * 16 + self.vertical_position
    }

    pub fn eye_subunits(&self) -> f64 {
        f64::from(self.spatial_eye()) / 16.0
    }

    pub fn dimensions(&self) -> (usize, usize) {
        match self.terrain {
            Terrain::Historical(layout, _) => (layout.width, layout.height),
            Terrain::Native(map, _) => map.dimensions(),
        }
    }

    pub fn tile(&self, x: i32, y: i32) -> u8 {
        let (width, height) = self.dimensions();
        if x < 0 || y < 0 || x as usize >= width || y as usize >= height {
            return b'#';
        }
        match self.terrain {
            Terrain::Historical(layout, tape) => {
                tape[layout.fields[0] + ENTRY * (y as usize * (width + 1) + x as usize)]
            }
            Terrain::Native(map, _) => map.tile(x, y).material(),
        }
    }

    pub fn explored(&self, x: usize, y: usize) -> u8 {
        let (width, height) = self.dimensions();
        if x >= width || y >= height {
            return b'.';
        }
        let value = match self.terrain {
            Terrain::Historical(layout, tape) => {
                tape[layout.fields[0] + ENTRY * (y * (width + 1) + x) + 1]
            }
            Terrain::Native(map, explored) => {
                let material = map.tile(x as i32, y as i32).material();
                if matches!(material, b'#' | b'D' | b'X')
                    || explored.get(y * width + x) == Some(&true)
                {
                    material
                } else {
                    0
                }
            }
        };
        if b"#DXACGHK".contains(&value) {
            value
        } else {
            b'.'
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn fixture() -> (Vec<u8>, Vec<u8>) {
        let mut descriptor = b"BFN\x01\x06\x06\0\x01".to_vec();
        let mut tape = vec![0; 400];
        let addresses = [
            100, 2, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 28,
        ];
        for cell in addresses {
            descriptor.extend(u16::to_le_bytes(cell));
        }
        tape[2] = 40;
        tape[4] = 40;
        tape[7] = 12;
        tape[8] = 8;
        tape[10] = 5;
        tape[16] = 1;
        for y in 0..6 {
            for x in 0..6 {
                if [0, 5].contains(&x) || [0, 5].contains(&y) {
                    tape[100 + 6 * (y * 7 + x)] = b'#';
                }
            }
        }
        (descriptor, tape)
    }

    #[test]
    fn validates_descriptor_and_reads_mutable_world() {
        let (mut descriptor, mut tape) = fixture();
        let layout = Layout::decode(&descriptor, &tape).unwrap();
        assert_eq!(layout.snapshot(&tape).unwrap().tile(3, 2), 0);
        tape[100 + 6 * (2 * 7 + 3)] = b'D';
        assert_eq!(layout.snapshot(&tape).unwrap().tile(3, 2), b'D');
        assert!(layout.snapshot(&tape[..1]).is_err());
        tape[8] = 255;
        assert!(layout.snapshot(&tape).is_err());
        descriptor[3] = 2;
        assert!(Layout::decode(&descriptor, &tape).is_err());
    }
}
