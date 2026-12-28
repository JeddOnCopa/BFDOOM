//! Read-only scene preparation for the isolated GPU preview.
use crate::{
    industrial::Surface,
    native_map::{Map, Tile},
};
use std::ops::Range;

pub const WALL: f32 = 1.23;
pub const DOOR: f32 = 0.94;

pub struct Environment {
    pub vertices: Vec<[f32; 6]>,
    pub fixed: Range<u32>,
    pub doors: Vec<((i32, i32), Range<u32>)>,
}

impl Environment {
    pub fn from_map(map: &Map) -> Self {
        let mut scene = Self {
            vertices: Vec::new(),
            fixed: 0..0,
            doors: Vec::new(),
        };
        let ceiling = map.ceiling.map_or(WALL, |units| f32::from(units) / 256.);
        let (width, height) = map.dimensions();
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                let tile = map.tile(x, y);
                let (a, b) = (x as f32, y as f32);
                if tile != Tile::Wall {
                    scene.quad(
                        [
                            [a, b, 0.],
                            [a + 1., b, 0.],
                            [a + 1., b + 1., 0.],
                            [a, b + 1., 0.],
                        ],
                        Surface::Floor,
                    );
                }
                scene.quad(
                    [
                        [a, b, ceiling],
                        [a + 1., b, ceiling],
                        [a + 1., b + 1., ceiling],
                        [a, b + 1., ceiling],
                    ],
                    Surface::Grate,
                );
                if matches!(tile, Tile::Wall | Tile::Exit) {
                    for (face, ((dx, dy), edge)) in edges(a, b).into_iter().enumerate() {
                        if map.tile(x + dx, y + dy) != Tile::Wall {
                            let base = if tile == Tile::Exit {
                                Surface::Corruption
                            } else if face < 2 {
                                Surface::WornConcrete
                            } else {
                                Surface::Concrete
                            };
                            scene.strip(edge, 0., WALL * 0.12, Surface::Polymer);
                            scene.strip(edge, WALL * 0.12, WALL * 0.87, base);
                            scene.strip(edge, WALL * 0.87, WALL * 0.89, Surface::Emissive);
                            scene.strip(
                                edge,
                                WALL * 0.89,
                                WALL.min(ceiling),
                                Surface::BrushedMetal,
                            );
                            if ceiling > WALL {
                                let mut bottom = WALL;
                                while bottom < ceiling {
                                    let top = (bottom + 0.5).min(ceiling);
                                    let first = scene.vertices.len();
                                    scene.strip(edge, bottom, top, base);
                                    for vertex in &mut scene.vertices[first..] {
                                        vertex[4] *= (top - bottom) * 2.;
                                    }
                                    bottom = top;
                                }
                            }
                        }
                    }
                }
            }
        }
        scene.fixed.end = scene.vertices.len() as u32;
        for y in 0..height as i32 {
            for x in 0..width as i32 {
                if map.tile(x, y) != Tile::Door {
                    continue;
                }
                let begin = scene.vertices.len() as u32;
                let (a, b) = (x as f32, y as f32);
                for (_, edge) in edges(a, b) {
                    let p = lerp(edge, 0.125);
                    let q = lerp(edge, 0.875);
                    scene.strip([edge[0], p], 0., DOOR, Surface::Steel);
                    scene.strip([q, edge[1]], 0., DOOR, Surface::Steel);
                    scene.strip([p, q], 0., DOOR * 0.075, Surface::Steel);
                    scene.strip([p, q], DOOR * 0.075, DOOR * 0.875, Surface::Panel);
                    scene.strip([p, q], DOOR * 0.875, DOOR, Surface::Steel);
                }
                scene.quad(
                    [
                        [a, b, DOOR],
                        [a + 1., b, DOOR],
                        [a + 1., b + 1., DOOR],
                        [a, b + 1., DOOR],
                    ],
                    Surface::Steel,
                );
                scene
                    .doors
                    .push(((x, y), begin..scene.vertices.len() as u32));
            }
        }
        scene
    }

    fn quad(&mut self, points: [[f32; 3]; 4], surface: Surface) {
        let uv = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
        for i in [0, 1, 2, 0, 2, 3] {
            let [x, y, z] = points[i];
            self.vertices
                .push([x, y, z, uv[i][0], uv[i][1], surface as usize as f32]);
        }
    }

    fn strip(
        &mut self,
        [[ax, ay], [bx, by]]: [[f32; 2]; 2],
        low: f32,
        high: f32,
        surface: Surface,
    ) {
        self.quad(
            [[ax, ay, high], [bx, by, high], [bx, by, low], [ax, ay, low]],
            surface,
        );
    }

    pub fn visible<'a>(&'a self, map: &'a Map) -> impl Iterator<Item = Range<u32>> + 'a {
        std::iter::once(self.fixed.clone()).chain(
            self.doors.iter().filter_map(|((x, y), range)| {
                (map.tile(*x, *y) == Tile::Door).then(|| range.clone())
            }),
        )
    }
}

fn edges(x: f32, y: f32) -> [((i32, i32), [[f32; 2]; 2]); 4] {
    [
        ((-1, 0), [[x, y], [x, y + 1.]]),
        ((1, 0), [[x + 1., y], [x + 1., y + 1.]]),
        ((0, -1), [[x, y], [x + 1., y]]),
        ((0, 1), [[x, y + 1.], [x + 1., y + 1.]]),
    ]
}

fn lerp([a, b]: [[f32; 2]; 2], t: f32) -> [f32; 2] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Same horizontal focal length and vertical horizon shift as the software camera.
pub fn camera_uniform(
    origin: (f64, f64),
    eye: f64,
    direction: (f64, f64),
    pitch: f64,
    fov: f64,
    aspect: f32,
    encode: bool,
) -> [[f32; 4]; 3] {
    let focal = (1. / (fov.to_radians() / 2.).tan()) as f32;
    [
        [
            origin.0 as f32,
            origin.1 as f32,
            eye as f32,
            ((pitch - 8.) / 8.) as f32,
        ],
        [
            direction.0 as f32,
            direction.1 as f32,
            focal,
            focal * aspect,
        ],
        [if encode { 1. } else { 0. }, 0., 0., 0.],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doors_have_independent_draw_ranges() {
        let original = include_str!("../assets/native/gunplay-lab.awmap");
        let map = Map::parse(original).unwrap();
        let opened = Map::parse(&original.replace('D', ".")).unwrap();
        let scene = Environment::from_map(&map);
        assert!(!scene.doors.is_empty());
        assert!(scene.vertices.len() as u32 > scene.fixed.end);
        assert_eq!(
            scene.visible(&opened).collect::<Vec<_>>(),
            vec![scene.fixed.clone()]
        );
        assert_eq!(scene.visible(&map).count(), scene.doors.len() + 1);
        assert!(scene.vertices.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn wall_and_door_faces_match_the_software_dda_at_eye_height() {
        let mut map = Map::parse(include_str!("../assets/native/gunplay-lab.awmap")).unwrap();
        let scene = Environment::from_map(&map);
        let origin = (8.5, 7.5);
        for opened in [false, true] {
            if opened {
                for &((x, y), _) in &scene.doors {
                    map.clear(x, y);
                }
            }
            for yaw in [-0.31_f64, -0.13, 0.0, 0.11, 0.23] {
                let (sin, cos) = yaw.sin_cos();
                let expected = crate::native::cast_tiles(
                    map.dimensions(),
                    |x, y| map.tile(x, y).material(),
                    origin,
                    (cos, sin),
                )
                .unwrap()
                .depth;
                let mut nearest = f64::INFINITY;
                for range in scene.visible(&map) {
                    for quad in
                        scene.vertices[range.start as usize..range.end as usize].chunks_exact(6)
                    {
                        let [a, b, c] = [quad[0], quad[1], quad[2]];
                        let eye = 0.75;
                        if !(f64::from(a[2].min(c[2]))..=f64::from(a[2].max(c[2]))).contains(&eye)
                            || a[2] == c[2]
                        {
                            continue;
                        }
                        let [x, y] = [f64::from(a[0]), f64::from(a[1])];
                        let inside = |axis, coord| {
                            let lo = f64::from(a[axis]).min(f64::from(b[axis]));
                            let hi = f64::from(a[axis]).max(f64::from(b[axis]));
                            (lo..=hi).contains(&coord)
                        };
                        let depth = if a[0] == b[0] {
                            let t = (x - origin.0) / cos;
                            inside(1, origin.1 + t * sin).then_some(t)
                        } else if sin.abs() > 1e-10 {
                            let t = (y - origin.1) / sin;
                            inside(0, origin.0 + t * cos).then_some(t)
                        } else {
                            None
                        };
                        if let Some(t) = depth.filter(|t| *t > 0.) {
                            nearest = nearest.min(t);
                        }
                    }
                }
                assert!(
                    (nearest - expected).abs() < 1e-8,
                    "opened={opened} yaw={yaw}: {nearest} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn camera_retains_substep_heading_projection_and_horizon() {
        let direction = crate::native::precise_look(0, 8, (0.25, 0.5)).0;
        let m = camera_uniform((2.5, 7.5), 0.75, direction, 8.5, 90., 16. / 9., true);
        assert!((m[1][2] - 1.).abs() < 1e-6 && (m[1][3] - 16. / 9.).abs() < 1e-6);
        assert!(m[1][1] > 0. && m[1][1] < 0.025);
        assert_eq!(m[0][3], 0.0625);
    }
}
