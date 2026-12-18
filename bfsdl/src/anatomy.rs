//! Visual hand resource. Positions and normals share an indexed closed skin.
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
}

pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<[u16; 3]>,
}

pub fn founder_mesh() -> &'static Mesh {
    static MESH: OnceLock<Mesh> = OnceLock::new();
    MESH.get_or_init(|| {
        decode(include_bytes!("../assets/founder-hand.mesh")).expect("founder asset is valid")
    })
}

fn decode(data: &[u8]) -> Option<Mesh> {
    let word = |offset| {
        Some(u32::from_le_bytes(
            data.get(offset..offset + 4)?.try_into().ok()?,
        ))
    };
    if data.get(..4)? != b"AWM1" {
        return None;
    }
    let count = word(4)? as usize;
    let faces = word(8)? as usize;
    let split = 12 + count.checked_mul(24)?;
    if count == 0
        || count > u16::MAX as usize
        || split.checked_add(faces.checked_mul(6)?)? != data.len()
    {
        return None;
    }
    let mut vertices = Vec::with_capacity(count);
    for bytes in data[12..split].chunks_exact(24) {
        let float =
            |index: usize| f32::from_le_bytes(bytes[index * 4..index * 4 + 4].try_into().unwrap());
        let position = [float(0), float(1), float(2)];
        let normal = [float(3), float(4), float(5)];
        if !position.into_iter().chain(normal).all(f32::is_finite) {
            return None;
        }
        vertices.push(Vertex { position, normal });
    }
    let mut triangles = Vec::with_capacity(faces);
    for bytes in data[split..].chunks_exact(6) {
        let index = |i| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let face = [index(0), index(2), index(4)];
        if face.iter().any(|&i| usize::from(i) >= count) {
            return None;
        }
        triangles.push(face);
    }
    Some(Mesh {
        vertices,
        triangles,
    })
}

pub use crate::viewmodel::volume::draw_anatomy;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesh_has_valid_normals_and_closed_edges() {
        let mesh = founder_mesh();
        let mut edges = std::collections::BTreeMap::new();
        for [a, b, c] in mesh.triangles.iter().copied() {
            assert!(a != b && b != c && c != a);
            for (a, b) in [(a, b), (b, c), (c, a)] {
                *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        assert!(edges.values().all(|&count| count == 2));
        assert!(mesh
            .vertices
            .iter()
            .all(|v| (v.normal.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-5));
        assert!(decode(b"AWM1").is_none());
    }
}
