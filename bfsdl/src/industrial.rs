//! Immutable development-generated RGB atlas for the software backend.
const TILE_BYTES: usize = (128 * 128 + 64 * 64 + 32 * 32) * 3;
const RGB: &[u8; TILE_BYTES * 11] = include_bytes!("../assets/industrial.rgb");

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Surface {
    Concrete,
    WornConcrete,
    BrushedMetal,
    Steel,
    Polymer,
    Panel,
    Grate,
    Floor,
    Textile,
    Emissive,
    Corruption,
}

impl Surface {
    pub const ALL: [Self; 11] = [
        Self::Concrete,
        Self::WornConcrete,
        Self::BrushedMetal,
        Self::Steel,
        Self::Polymer,
        Self::Panel,
        Self::Grate,
        Self::Floor,
        Self::Textile,
        Self::Emissive,
        Self::Corruption,
    ];

    pub(crate) fn plane_sampler(self, footprint: f64) -> PlaneSampler {
        let (bits, mip) = if footprint >= 4.0 {
            (5, 128 * 128 + 64 * 64)
        } else if footprint >= 2.0 {
            (6, 128 * 128)
        } else {
            (7, 0)
        };
        let start = self as usize * TILE_BYTES + mip * 3;
        PlaneSampler {
            pixels: &RGB[start..start + (3 << (2 * bits))],
            bits,
        }
    }

    pub fn sample(self, u: f64, v: f64, footprint: f64) -> [u8; 3] {
        let (size, mip) = if footprint >= 4.0 {
            (32, 128 * 128 + 64 * 64)
        } else if footprint >= 2.0 {
            (64, 128 * 128)
        } else {
            (128, 0)
        };
        let index = |value: f64| (value.rem_euclid(1.0) * size as f64) as usize % size;
        let offset = self as usize * TILE_BYTES + (mip + index(v) * size + index(u)) * 3;
        [RGB[offset], RGB[offset + 1], RGB[offset + 2]]
    }
}

/// Coordinates use signed Q16 tiles. The low bits give repeat addressing.
pub(crate) struct PlaneSampler {
    pixels: &'static [u8],
    bits: u32,
}

impl PlaneSampler {
    pub(crate) fn sample(&self, u: i32, v: i32) -> [u8; 3] {
        let shift = 16 - self.bits;
        let x = usize::from(u as u16) >> shift;
        let y = usize::from(v as u16) >> shift;
        let start = ((y << self.bits) | x) * 3;
        [
            self.pixels[start],
            self.pixels[start + 1],
            self.pixels[start + 2],
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_uvs_and_mips_are_valid_for_all_tiles() {
        for surface in Surface::ALL {
            for footprint in [1.0, 2.0, 4.0] {
                let sample = surface.sample(0.125, 0.375, footprint);
                assert_eq!(sample, surface.sample(-0.875, 3.375, footprint));
            }
            let origin = surface.sample(0.0, 0.0, 1.0);
            assert!((1..64).any(|i| surface.sample(i as f64 / 64.0, 0.25, 1.0) != origin));
        }
    }
}
