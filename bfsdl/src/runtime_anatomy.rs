//! Exported textured anatomy. Shared immutable data and reusable posed buffers.
use crate::anatomy::Vertex;
use std::sync::OnceLock;

const SIDE: usize = 512;
const RGB: &[u8; SIDE * SIDE * 3] = include_bytes!("../assets/founder-skin.rgb");
const BONES: usize = 18;

pub(crate) struct Joint {
    pub parent: u8,
    pub pivot: [f32; 3],
    pub axis: [f32; 3],
}

pub(crate) struct Weighted {
    pub vertex: Vertex,
    pub uv: [f32; 2],
    pub joints: [u8; 4],
    pub weights: [u16; 4],
}

pub(crate) struct Asset {
    pub joints: [Joint; BONES],
    pub vertices: Vec<Weighted>,
    pub faces: Vec<[u16; 3]>,
}

impl Asset {
    fn parse(data: &[u8]) -> Option<Self> {
        if data.get(..4)? != b"AWT1" {
            return None;
        }
        let read_u32 = |i| Some(u32::from_le_bytes(data.get(i..i + 4)?.try_into().ok()?));
        let count = read_u32(4)? as usize;
        let faces = read_u32(8)? as usize;
        let start = 12 + BONES * 28;
        let end = start + count.checked_mul(44)?;
        if count == 0 || count > 65535 || end.checked_add(faces.checked_mul(6)?)? != data.len() {
            return None;
        }
        let float = |i| f32::from_le_bytes(data[i..i + 4].try_into().unwrap());
        let joints = std::array::from_fn(|i| {
            let base = 12 + i * 28;
            Joint {
                parent: data[base],
                pivot: std::array::from_fn(|j| float(base + 4 + j * 4)),
                axis: std::array::from_fn(|j| float(base + 16 + j * 4)),
            }
        });
        for (i, joint) in joints.iter().enumerate() {
            if (i == 0 && joint.parent != 255)
                || (i != 0 && usize::from(joint.parent) >= i)
                || !joint
                    .pivot
                    .into_iter()
                    .chain(joint.axis)
                    .all(f32::is_finite)
                || (joint.axis.iter().map(|x| x * x).sum::<f32>() - 1.0).abs() > 0.001
            {
                return None;
            }
        }
        let mut vertices = Vec::with_capacity(count);
        for n in 0..count {
            let i = start + n * 44;
            let position = std::array::from_fn(|j| float(i + j * 4));
            let normal = std::array::from_fn(|j| float(i + 12 + j * 4));
            let uv = [float(i + 24), float(i + 28)];
            let joints = data[i + 32..i + 36].try_into().unwrap();
            let weights = std::array::from_fn(|j| {
                u16::from_le_bytes([data[i + 36 + 2 * j], data[i + 37 + 2 * j]])
            });
            let v = Weighted {
                vertex: Vertex { position, normal },
                uv,
                joints,
                weights,
            };
            if !position.into_iter().chain(normal).all(f32::is_finite)
                || !uv.into_iter().all(|x| (0.0..=1.0).contains(&x))
                || v.joints.into_iter().any(|x| usize::from(x) >= BONES)
                || v.weights.into_iter().map(u32::from).sum::<u32>() != 65535
            {
                return None;
            }
            vertices.push(v);
        }
        let mut triangles = Vec::with_capacity(faces);
        for bytes in data[end..].chunks_exact(6) {
            let face =
                std::array::from_fn(|i| u16::from_le_bytes([bytes[i * 2], bytes[i * 2 + 1]]));
            if face.iter().any(|&i| usize::from(i) >= count) {
                return None;
            }
            triangles.push(face);
        }
        Some(Self {
            joints,
            vertices,
            faces: triangles,
        })
    }
}

pub(crate) fn asset() -> &'static Asset {
    static ASSET: OnceLock<Asset> = OnceLock::new();
    ASSET.get_or_init(|| {
        Asset::parse(include_bytes!("../assets/founder-runtime.mesh"))
            .expect("valid baked hand asset")
    })
}

pub(crate) fn skin_rgb() -> &'static [u8] {
    RGB
}

pub(crate) fn texel(u: f32, v: f32) -> [u8; 3] {
    let x = ((u * SIDE as f32) as usize).min(SIDE - 1);
    let y = ((v * SIDE as f32) as usize).min(SIDE - 1);
    let i = 3 * (y * SIDE + x);
    [RGB[i], RGB[i + 1], RGB[i + 2]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exported_bind_pose_and_four_weight_skin_reuse_the_buffer() {
        let mut hand = HandBuffers::default();
        let mesh = asset();
        hand.skin(0.);
        assert!(hand.posed.iter().zip(&mesh.vertices).all(|(posed, bind)| {
            posed
                .position
                .iter()
                .zip(bind.vertex.position)
                .all(|(a, b)| (a - b).abs() < 1e-5)
        }));
        let capacity = hand.posed.capacity();
        for grip in [0.25, 0.6, 1.0] {
            hand.skin(grip);
            assert_eq!(hand.posed.capacity(), capacity);
            assert!(hand
                .posed
                .iter()
                .zip(&mesh.vertices)
                .any(|(a, b)| a.position != b.vertex.position));
            assert!(hand.posed.iter().all(|v| {
                v.position.into_iter().all(f32::is_finite)
                    && (v.normal.iter().map(|n| n * n).sum::<f32>() - 1.).abs() < 1e-4
            }));
        }
    }

    #[test]
    fn exported_data_validates_with_expected_topology() {
        let a = asset();
        assert_eq!(a.faces.len(), 4184);
        assert!(a.vertices.len() >= 2094);
        assert!(a
            .vertices
            .iter()
            .any(|v| v.weights.iter().filter(|&&w| w > 0).count() >= 3));
        assert!(Asset::parse(b"AWT1").is_none());
        assert!(RGB.windows(3).any(|pixel| pixel[0] != pixel[1]));
    }
}

#[derive(Default)]
pub(crate) struct HandBuffers {
    pub posed: Vec<Vertex>,
    pub projected: Vec<[f32; 3]>,
    pub times: [std::time::Duration; 2],
}

impl HandBuffers {
    pub fn skin(&mut self, grip: f32) {
        use crate::anatomy_rig::{Joint, Transform};
        let data = asset();
        let t = grip.clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        let mut transforms = [Transform::IDENTITY; BONES];
        for (i, j) in data.joints.iter().enumerate() {
            let angle = i.checked_sub(3).map_or(0., |p| {
                -[0.90, 1.06, 0.57][p % 3] * t * if p < 3 { 0.47 } else { 1.0 }
            });
            let local = Transform::around(
                Joint {
                    parent: j.parent,
                    pivot: j.pivot,
                    axis: j.axis,
                },
                angle,
            );
            transforms[i] = if i == 0 {
                local
            } else {
                transforms[usize::from(j.parent)].compose(local)
            };
        }
        self.posed.clear();
        self.posed.extend(data.vertices.iter().map(|source| {
            let mut position = [0.; 3];
            let mut normal = [0.; 3];
            for (bone, weight) in source.joints.into_iter().zip(source.weights) {
                if weight == 0 {
                    continue;
                }
                let t = transforms[usize::from(bone)];
                let p = t.point(source.vertex.position);
                let n = t.vector(source.vertex.normal);
                let w = f32::from(weight) / 65535.;
                for i in 0..3 {
                    position[i] += p[i] * w;
                    normal[i] += n[i] * w;
                }
            }
            let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-8);
            Vertex {
                position,
                normal: normal.map(|n| n / length),
            }
        }));
    }
}
