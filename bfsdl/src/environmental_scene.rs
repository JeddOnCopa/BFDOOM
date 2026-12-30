//! Bounded static Wavefront OBJ subset. Geometry here has no collision authority.
use std::{collections::HashSet, ops::Range};

pub const MAX_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ITEMS: usize = 300_000;
pub const MATERIALS: [&str; 11] = [
    "concrete",
    "worn_concrete",
    "brushed_metal",
    "steel",
    "polymer",
    "panel",
    "grate",
    "floor",
    "textile",
    "emissive",
    "corruption",
];

pub struct StaticScene {
    pub vertices: Vec<[f32; 6]>,
    pub objects: Vec<(String, Range<usize>)>,
    pub bounds: [[f32; 3]; 2],
}

fn vector<const N: usize>(tokens: impl Iterator<Item = impl AsRef<str>>) -> Option<[f32; N]> {
    let mut tokens = tokens;
    let mut result = [0_f32; N];
    for component in &mut result {
        *component = tokens.next()?.as_ref().parse().ok()?;
        if !component.is_finite() || component.abs() > 4096. {
            return None;
        }
    }
    tokens.next().is_none().then_some(result)
}

fn vertex_ref(token: &str, lengths: [usize; 3]) -> Option<[usize; 3]> {
    let mut parts = token.split('/');
    let mut result = [0; 3];
    for (index, length) in result.iter_mut().zip(lengths) {
        *index = parts.next()?.parse::<usize>().ok()?.checked_sub(1)?;
        if *index >= length {
            return None;
        }
    }
    parts.next().is_none().then_some(result)
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a.into_iter().zip(b).map(|(a, b)| a * b).sum()
}

impl StaticScene {
    pub fn load(path: &std::path::Path) -> Result<Self, String> {
        use std::io::Read;
        let file = std::fs::File::open(path).map_err(|err| format!("{}: {err}", path.display()))?;
        let mut source = String::new();
        file.take(MAX_BYTES + 1)
            .read_to_string(&mut source)
            .map_err(|err| err.to_string())?;
        Self::parse(&source)
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        if source.len() as u64 > MAX_BYTES {
            return Err("environment OBJ exceeds 16 MiB".into());
        }
        let (mut positions, mut uvs, mut normals) = (Vec::new(), Vec::new(), Vec::new());
        let mut scene = Self {
            vertices: Vec::new(),
            objects: Vec::new(),
            bounds: [[f32::INFINITY; 3], [f32::NEG_INFINITY; 3]],
        };
        let mut names = HashSet::new();
        let mut material = None;
        for (line, raw) in source.lines().enumerate() {
            let problem = |message: &str| format!("OBJ line {}: {message}", line + 1);
            let mut tokens = raw.split('#').next().unwrap_or("").split_ascii_whitespace();
            let Some(tag) = tokens.next() else { continue };
            match tag {
                "v" => {
                    positions.push(vector::<3>(tokens).ok_or_else(|| problem("invalid position"))?)
                }
                "vt" => uvs.push(vector::<2>(tokens).ok_or_else(|| problem("invalid UV"))?),
                "vn" => {
                    let normal = vector::<3>(tokens).ok_or_else(|| problem("invalid normal"))?;
                    if !(0.99..=1.01).contains(&dot(normal, normal)) {
                        return Err(problem("normal must have unit length"));
                    }
                    normals.push(normal);
                }
                "o" => {
                    let name = tokens.next().ok_or_else(|| problem("missing object ID"))?;
                    if tokens.next().is_some() || !names.insert(name) {
                        return Err(problem("invalid or duplicate object ID"));
                    }
                    let start = scene.vertices.len();
                    scene.objects.push((name.into(), start..start));
                    material = None;
                }
                "usemtl" => {
                    material = tokens
                        .next()
                        .and_then(|name| MATERIALS.iter().position(|&m| m == name));
                    if material.is_none() || tokens.next().is_some() {
                        return Err(problem("unknown material"));
                    }
                }
                "f" => {
                    let lengths = [positions.len(), uvs.len(), normals.len()];
                    let corners = [tokens.next(), tokens.next(), tokens.next()]
                        .map(|token| token.and_then(|token| vertex_ref(token, lengths)));
                    let [Some(a), Some(b), Some(c)] = corners else {
                        return Err(problem("invalid v/vt/vn face indices"));
                    };
                    if tokens.next().is_some() {
                        return Err(problem("expected triangles"));
                    }
                    let surface = material.ok_or_else(|| problem("face without material"))?;
                    let (_, range) = scene
                        .objects
                        .last_mut()
                        .ok_or_else(|| problem("face without object"))?;
                    let [p, q, r] = [positions[a[0]], positions[b[0]], positions[c[0]]];
                    let [x, y, z] = std::array::from_fn(|i| q[i] - p[i]);
                    let [u, v, w] = std::array::from_fn(|i| r[i] - p[i]);
                    let face = [y * w - z * v, z * u - x * w, x * v - y * u];
                    if dot(face, face) <= 1e-14
                        || [a, b, c]
                            .iter()
                            .any(|corner| dot(face, normals[corner[2]]) <= 0.)
                    {
                        return Err(problem("degenerate face or inconsistent corner normal"));
                    }
                    for [position, uv, _] in [a, b, c] {
                        let point = positions[position];
                        for (axis, value) in point.into_iter().enumerate() {
                            scene.bounds[0][axis] = scene.bounds[0][axis].min(value);
                            scene.bounds[1][axis] = scene.bounds[1][axis].max(value);
                        }
                        let [x, y, z] = point;
                        let [u, v] = uvs[uv];
                        scene.vertices.push([x, y, z, u, v, surface as f32]);
                    }
                    range.end = scene.vertices.len();
                }
                _ => return Err(problem("unsupported OBJ statement")),
            }
            if [
                positions.len(),
                uvs.len(),
                normals.len(),
                scene.vertices.len(),
                names.len(),
            ]
            .into_iter()
            .any(|count| count > MAX_ITEMS)
            {
                return Err(problem("scene exceeds element budget"));
            }
        }
        if scene.vertices.is_empty() || scene.objects.iter().any(|(_, range)| range.is_empty()) {
            return Err("empty environment or object".into());
        }
        Ok(scene)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRIANGLE: &str = "o slab\nv 1 2 3\nv 3 2 3\nv 1 5 3\nvt 0 0\nvt 2 0\nvt 0 3\nvn 0 0 1\nusemtl steel\nf 1/1/1 2/2/1 3/3/1\n";

    #[test]
    fn loads_scaled_geometry_uv_material_and_bounds() {
        let mesh = StaticScene::parse(TRIANGLE).unwrap();
        assert_eq!(mesh.vertices[1], [3., 2., 3., 2., 0., 3.]);
        assert_eq!(mesh.objects, vec![("slab".into(), 0..3)]);
        assert_eq!(mesh.bounds, [[1., 2., 3.], [3., 5., 3.]]);
    }

    #[test]
    fn rejects_invalid_indices_normals_coordinates_and_materials() {
        for (from, to) in [
            ("3/3/1", "4/3/1"),
            ("3/3/1", "0/3/1"),
            ("0 0 1", "0 0 -1"),
            ("0 0 1", "0 0 2"),
            ("1 2 3", "NaN 2 3"),
            ("1 2 3", "5000 2 3"),
            ("steel", "missing"),
            ("usemtl steel", ""),
            ("3/3/1", "3/3/1 1/1/1"),
        ] {
            assert!(
                StaticScene::parse(&TRIANGLE.replace(from, to)).is_err(),
                "{to}"
            );
        }
        assert!(StaticScene::parse(&format!("{TRIANGLE}{TRIANGLE}")).is_err());
    }
}
