//! Hierarchical CPU skinning for the isolated founder anatomy preview.
use crate::anatomy::{founder_mesh, Vertex};
use std::sync::OnceLock;

pub const JOINTS: usize = 18;
type Point = [f32; 3];

#[derive(Clone, Copy)]
pub(crate) struct Joint {
    pub(crate) parent: u8,
    pub(crate) pivot: Point,
    pub(crate) axis: Point,
}

#[derive(Clone, Copy)]
struct Weight {
    joints: [u8; 2],
    second: u16,
}

pub struct Rig {
    joints: [Joint; JOINTS],
    weights: Vec<Weight>,
}

#[derive(Clone, Copy)]
pub struct Pose(pub [f32; JOINTS]);

impl Pose {
    pub const OPEN: Self = Self([0.0; JOINTS]);
    pub const CURLED: Self = Self([
        0., 0.12, -0.08, -0.30, -0.25, -0.14, -0.58, -0.57, -0.38, -0.62, -0.61, -0.43, -0.58,
        -0.63, -0.43, -0.52, -0.56, -0.36,
    ]);
    pub const RELAXED: Self = Self([
        0., -0.09, -0.02, -0.14, -0.12, -0.09, -0.13, -0.22, -0.15, -0.21, -0.28, -0.14, -0.23,
        -0.34, -0.19, -0.29, -0.37, -0.22,
    ]);

    pub fn blend(self, to: Self, progress: f32) -> Self {
        let t = progress.clamp(0., 1.);
        let t = t * t * (3. - 2. * t);
        Self(std::array::from_fn(|i| self.0[i] * (1. - t) + to.0[i] * t))
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Transform {
    rows: [[f32; 3]; 3],
    translation: Point,
}

impl Transform {
    pub(crate) const IDENTITY: Self = Self {
        rows: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
        translation: [0.; 3],
    };

    pub(crate) fn vector(self, p: Point) -> Point {
        self.rows
            .map(|row| row[0] * p[0] + row[1] * p[1] + row[2] * p[2])
    }

    pub(crate) fn point(self, p: Point) -> Point {
        let p = self.vector(p);
        std::array::from_fn(|i| p[i] + self.translation[i])
    }

    pub(crate) fn around(joint: Joint, angle: f32) -> Self {
        let [x, y, z] = joint.axis;
        let (s, c) = angle.sin_cos();
        let k = 1. - c;
        let mut local = Self {
            rows: [
                [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
                [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
                [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
            ],
            translation: [0.; 3],
        };
        let pivot = local.vector(joint.pivot);
        local.translation = std::array::from_fn(|i| joint.pivot[i] - pivot[i]);
        local
    }

    pub(crate) fn compose(self, child: Self) -> Self {
        let cols = std::array::from_fn(|i| self.vector(child.rows.map(|row| row[i])));
        Self {
            rows: std::array::from_fn(|i| cols.map(|col| col[i])),
            translation: self.point(child.translation),
        }
    }
}

pub fn founder_rig() -> &'static Rig {
    static RIG: OnceLock<Rig> = OnceLock::new();
    RIG.get_or_init(|| {
        Rig::decode(include_bytes!("../assets/founder-hand.rig")).expect("rig is valid")
    })
}

impl Rig {
    fn decode(bytes: &[u8]) -> Option<Self> {
        let mesh = founder_mesh();
        let word = |i| Some(u32::from_le_bytes(bytes.get(i..i + 4)?.try_into().ok()?));
        if bytes.get(..4)? != b"AWR1"
            || word(4)? as usize != JOINTS
            || word(8)? as usize != mesh.vertices.len()
        {
            return None;
        }
        let split = 12 + 28 * JOINTS;
        if bytes.len() != split + 4 * mesh.vertices.len() {
            return None;
        }
        let joints = std::array::from_fn(|i| {
            let offset = 12 + 28 * i;
            let f = |j: usize| {
                f32::from_le_bytes(
                    bytes[offset + 4 + j * 4..offset + 8 + j * 4]
                        .try_into()
                        .unwrap(),
                )
            };
            Joint {
                parent: bytes[offset],
                pivot: [f(0), f(1), f(2)],
                axis: [f(3), f(4), f(5)],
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
                || (joint.axis.iter().map(|v| v * v).sum::<f32>() - 1.).abs() > 1e-4
            {
                return None;
            }
        }
        let weights = bytes[split..]
            .chunks_exact(4)
            .map(|w| Weight {
                joints: [w[0], w[1]],
                second: u16::from_le_bytes([w[2], w[3]]),
            })
            .collect::<Vec<_>>();
        if weights
            .iter()
            .any(|w| w.joints.iter().any(|&i| usize::from(i) >= JOINTS))
        {
            return None;
        }
        Some(Self { joints, weights })
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(&self.joints) + std::mem::size_of_val(self.weights.as_slice())
    }

    pub fn skin(&self, pose: Pose, output: &mut Vec<Vertex>) {
        let mut transforms = [Transform::IDENTITY; JOINTS];
        for (i, joint) in self.joints.iter().copied().enumerate() {
            let local = Transform::around(joint, pose.0[i]);
            transforms[i] = if i == 0 {
                local
            } else {
                transforms[usize::from(joint.parent)].compose(local)
            };
        }
        output.clear();
        output.extend(
            founder_mesh()
                .vertices
                .iter()
                .zip(&self.weights)
                .map(|(v, w)| {
                    let [a, b] = w.joints.map(|i| transforms[usize::from(i)]);
                    let t = f32::from(w.second) / 65535.;
                    let blend =
                        |p: Point, q: Point| std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t);
                    let normal = blend(a.vector(v.normal), b.vector(v.normal));
                    let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-8);
                    Vertex {
                        position: blend(a.point(v.position), b.point(v.position)),
                        normal: normal.map(|x| x / length),
                    }
                }),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bind_pose_is_identity_and_blended_shapes_reuse_one_skin() {
        let rig = founder_rig();
        let mesh = founder_mesh();
        let mut vertices = Vec::new();
        rig.skin(Pose::OPEN, &mut vertices);
        assert!(vertices
            .iter()
            .zip(&mesh.vertices)
            .all(|(a, b)| a.position == b.position));
        let capacity = vertices.capacity();
        for pose in [
            Pose::RELAXED,
            Pose::OPEN.blend(Pose::CURLED, 0.5),
            Pose::CURLED,
        ] {
            rig.skin(pose, &mut vertices);
            assert_eq!(capacity, vertices.capacity());
            assert!(vertices
                .iter()
                .all(|v| v.position.into_iter().all(f32::is_finite)));
            assert!(vertices
                .iter()
                .zip(&mesh.vertices)
                .any(|(a, b)| a.position != b.position));
            assert!(vertices
                .iter()
                .all(|v| (v.normal.iter().map(|x| x * x).sum::<f32>() - 1.).abs() < 1e-4));
        }
    }
}
