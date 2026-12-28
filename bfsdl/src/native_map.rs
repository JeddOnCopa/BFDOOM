//! Version 1 stores the existing map raster and ordered spawn records.

use crate::spatial::{Point, TILE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Door,
    Ammo,
    Shotgun,
    Shells,
    Key,
    Health,
    Exit,
}

impl Tile {
    fn decode(value: u8) -> Option<Self> {
        Some(match value {
            b'#' => Self::Wall,
            b'.' => Self::Floor,
            b'D' => Self::Door,
            b'A' => Self::Ammo,
            b'G' => Self::Shotgun,
            b'C' => Self::Shells,
            b'K' => Self::Key,
            b'H' => Self::Health,
            b'X' => Self::Exit,
            _ => return None,
        })
    }
    pub(crate) fn material(self) -> u8 {
        match self {
            Self::Wall => b'#',
            Self::Floor => 0,
            Self::Door => b'D',
            Self::Ammo => b'A',
            Self::Shotgun => b'G',
            Self::Shells => b'C',
            Self::Key => b'K',
            Self::Health => b'H',
            Self::Exit => b'X',
        }
    }

    pub fn blocks_movement(self) -> bool {
        matches!(self, Self::Door | Self::Wall)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Sentry,
    Stalker,
    Tank,
    Boss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spawn {
    pub family: Family,
    pub position: Point,
}

pub struct Map {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    pub(crate) ceiling: Option<u16>,
    pub player: Point,
    pub enemies: Vec<Spawn>,
}

impl Map {
    pub fn parse(source: &str) -> Result<Self, &'static str> {
        let mut lines = source.lines();
        if lines.next() != Some("AWMAP 1") {
            return Err("unsupported AWMAP header");
        }
        let mut fields = lines
            .next()
            .ok_or("missing AWMAP dimensions")?
            .split_ascii_whitespace();
        let value = |field: Option<&str>| {
            field
                .and_then(|raw| raw.parse::<usize>().ok())
                .ok_or("invalid AWMAP coordinate")
        };
        let (width, height, x, y) = (
            value(fields.next())?,
            value(fields.next())?,
            value(fields.next())?,
            value(fields.next())?,
        );
        if fields.next().is_some() || !(4..=48).contains(&width) || !(4..=48).contains(&height) {
            return Err("invalid AWMAP dimensions");
        }
        let mut tiles = Vec::with_capacity(width * height);
        for y in 0..height {
            let row = lines.next().ok_or("missing AWMAP row")?;
            if row.len() != width {
                return Err("invalid AWMAP row length");
            }
            for (x, byte) in row.bytes().enumerate() {
                let tile = Tile::decode(byte).ok_or("unknown AWMAP tile")?;
                if (x == 0 || y == 0 || x == width - 1 || y == height - 1) && tile != Tile::Wall {
                    return Err("AWMAP boundary must be solid");
                }
                tiles.push(tile);
            }
        }
        let walkable = |x, y| x < width && y < height && tiles[y * width + x] == Tile::Floor;
        let center = |x: usize, y: usize| Point {
            x: x as i32 * TILE + TILE / 2,
            y: y as i32 * TILE + TILE / 2,
        };
        if !walkable(x, y) {
            return Err("invalid AWMAP player spawn");
        }
        let player = center(x, y);
        let mut enemies: Vec<Spawn> = Vec::new();
        for line in lines {
            let mut fields = line.split_ascii_whitespace();
            let family = match fields.next() {
                Some("E") => Family::Sentry,
                Some("S") => Family::Stalker,
                Some("T") => Family::Tank,
                Some("Z") => Family::Boss,
                _ => return Err("unknown AWMAP family"),
            };
            let (x, y) = (value(fields.next())?, value(fields.next())?);
            if fields.next().is_some()
                || !walkable(x, y)
                || enemies.len() == crate::bridge::MAX_ACTORS
            {
                return Err("invalid AWMAP enemy spawn");
            }
            let position = center(x, y);
            if position == player || enemies.iter().any(|spawn| spawn.position == position) {
                return Err("duplicate AWMAP spawn");
            }
            enemies.push(Spawn { family, position });
        }
        Ok(Self {
            width,
            height,
            tiles,
            ceiling: None,
            player,
            enemies,
        })
    }

    pub(crate) fn clear(&mut self, x: i32, y: i32) {
        self.tiles[y as usize * self.width + x as usize] = Tile::Floor;
    }

    pub(crate) fn surface_height(&self, material: u8) -> Option<f64> {
        if matches!(material, b'#' | b'X') {
            if let Some(units) = self.ceiling {
                return Some(f64::from(units) / 256.);
            }
        }
        crate::native::surface_height(material)
    }

    pub(crate) fn obstacles(&self) -> impl Iterator<Item = [(i64, i64); 3]> + '_ {
        self.tiles.iter().enumerate().filter_map(|(index, tile)| {
            let material = match tile {
                Tile::Wall => b'#',
                Tile::Exit => b'X',
                Tile::Door => b'D',
                _ => return None,
            };
            let height = self.surface_height(material)?;
            let unit = i64::from(TILE);
            let x = (index % self.width) as i64 * unit;
            let y = (index / self.width) as i64 * unit;
            Some([
                (x, x + unit),
                (y, y + unit),
                (0, (height * f64::from(TILE)).round() as i64),
            ])
        })
    }

    pub fn dimensions(&self) -> (usize, usize) {
        (self.width, self.height)
    }

    pub fn tile(&self, x: i32, y: i32) -> Tile {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return Tile::Wall;
        }
        self.tiles[y as usize * self.width + x as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_core::Weapon;
    use crate::native_player::{JumpProfile, Player, PlayerInput};

    #[test]
    fn converted_nightfall_preserves_level_order_and_boss_spawn() {
        let sources = [
            include_str!("../assets/native/nightfall-1.awmap"),
            include_str!("../assets/native/nightfall-2.awmap"),
            include_str!("../assets/native/nightfall-3.awmap"),
        ];
        let expected = [
            [Family::Sentry; 4],
            [
                Family::Stalker,
                Family::Sentry,
                Family::Tank,
                Family::Sentry,
            ],
            [Family::Sentry, Family::Sentry, Family::Sentry, Family::Boss],
        ];
        for (source, families) in sources.into_iter().zip(expected) {
            let map = Map::parse(source).unwrap();
            assert_eq!(map.dimensions(), (16, 16));
            assert_eq!(
                map.enemies
                    .iter()
                    .map(|enemy| enemy.family)
                    .collect::<Vec<_>>(),
                families
            );
            assert_eq!(
                map.tiles.iter().filter(|tile| **tile == Tile::Exit).count(),
                1
            );
        }
    }

    #[test]
    fn converted_lab_moves_and_hits_boundary_without_the_vm() {
        let map = Map::parse(include_str!("../assets/native/gunplay-lab.awmap")).unwrap();
        assert_eq!(map.enemies.len(), 3);
        assert_eq!(map.tile(10, 7), Tile::Door);
        let run = || {
            let mut player = Player::new(map.player, 128, JumpProfile::Ms550, 768).unwrap();
            for _ in 0..60 {
                player.step(
                    PlayerInput {
                        forward: true,
                        ..PlayerInput::default()
                    },
                    Weapon::Pistol,
                    |body| body.fits(&|x, y| map.tile(x, y).blocks_movement()),
                );
            }
            player.snapshot()
        };
        assert_eq!(run(), run());
        assert_eq!(run().position.x, TILE + 32);
        assert!(Map::parse("AWMAP 2\n4 4 1 1\n").is_err());
    }
}
