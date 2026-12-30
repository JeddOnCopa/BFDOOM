//! Original indexed pixel layers for the first-person viewmodel.

struct Layer {
    anchor: (i32, i32),
    rows: &'static [&'static str],
}

const SLEEVE: Layer = Layer {
    anchor: (-19, -5),
    rows: &[
        "             ssss",
        "           ssbbbb",
        "          sbbbbbB",
        "        ssbbbbbBB",
        "      ssbbbbbbBB ",
        "    ssbbbbbbBBB  ",
        "  ssbbbbbbbBBB   ",
        " ssbbbbbBBBBB    ",
        "ssbbbBBBBBBB     ",
        "bbbbBBBBBBB      ",
        "bbbBBBBBBB       ",
    ],
};
const GLOVE: Layer = Layer {
    anchor: (-11, -12),
    rows: &[
        "       gggg",
        "     ggllllgg",
        "    gllhhhllgg",
        "   gllhhhhhllgg",
        "  gllhhghhlllgg",
        "  gllhhgllggggg",
        " gllhgggllgggg ",
        " gllgggllgggg  ",
        " gglggllgggg   ",
        " gggggggggg    ",
        " ggggggggg     ",
    ],
};
const PISTOL: Layer = Layer {
    anchor: (-7, -37),
    rows: &[
        "      F",
        "     FFF",
        "    ooooo",
        "   oSSSSSo",
        "   oShhSSo",
        "   oShhMSo",
        "   oShhMSo",
        "   oShhMSo",
        "  ooShhMSoo",
        "  oSShhMSSo",
        "  oSShhMMSoo",
        "  oSShhMMSoo",
        "  oSShhMMSoo",
        "  oSShhMSMoo",
        "  oSShhMSMoo",
        "  oSShhMSMoo",
        "  oShhhrMMoo",
        "  oShhrMMMoo",
        "  oShhrrMMoo",
        "  oShhrMMMoo",
        "  oShhrrMMoo",
        "  oShhrMMMoo",
        "  oShhrrMMoo",
        "  oShhrMMMoo",
        "  oRRRRRRRoo",
        "  oRooFooRoo",
        "  oRoooooRoo",
        "   ooGGGooo",
        "   oGlllGoo",
        "   oGlglGoo",
        "   oGlllGoo",
        "   ooGGGooo",
    ],
};
const MAGAZINE: Layer = Layer {
    anchor: (0, 0),
    rows: &[
        " SSS ", "oMMM o", "oMhrMo", "oMhrMo", "oMhrMo", "oMhMMo", "oMMMMo", " oRRRo",
    ],
};
const ROUND: Layer = Layer {
    anchor: (0, 0),
    rows: &[" p ", " p ", "aaa", "aAa", "aaa"],
};

const SHOTGUN: Layer = Layer {
    anchor: (-9, -53),
    rows: &[
        "        F",
        "       oSo",
        "      oSShMo",
        "      oSShMo",
        "      oSShMo",
        "      oSShMo",
        "      oSShMo",
        "      oSShMo",
        "      oSShMo",
        "     ooSShMoo",
        "    ooSSShMMoo",
        "    owwSSMWWoo",
        "    owwSSMWWoo",
        "   owwwSSMWWWoo",
        "   owwWSSMWWWoo",
        "   owWWSSMWwWoo",
        "   owwWSSMWWWoo",
        "   owWWSSMWwWoo",
        "   owwWSSMWWWoo",
        "    owWSSMWwoo",
        "     oWWSSWoo",
        "     ooSSMoo",
        "    oSSSSMMoo",
        "    oSShSMMoo",
        "    oShSSMMoo",
        "    oSSSMMRoo",
        "    oSSMRMMoo",
        "    oSSMRMMoo",
        "    oRRFMRRoo",
        "    oRRMMRRoo",
        "     owWwWoo",
        "     owWwWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "      oWWoo",
        "       ooo",
    ],
};
const RIFLE: Layer = Layer {
    anchor: (-11, -58),
    rows: &[
        "         oFFo",
        "         oRRo",
        "        oRMMRo",
        "        oSMMSoo",
        "        oSMMSo",
        "       oRSMMSRo",
        "       oRSMMSRo",
        "       oRSMMSRo",
        "      ooRShMSRoo",
        "     oTTTRhMRTTToo",
        "    oTTTTRhMRTQVTo",
        "    oTVVTRhMRTVVTo",
        "    oTTTTRhMRTTTTo",
        "    oTVVTRhMRTVVTo",
        "    oTTTTRhMRTTTTo",
        "    oTVVTRhMRTVVTo",
        "    oTTTTRhMRTTTTo",
        "    oTVVTRhMRTVVTo",
        "    oTTTTRhMRTTTTo",
        "    oTVVTRhMRTVVTo",
        "    oTTTTShMTTTToo",
        "    ooTTTSMMTTToo",
        "     oRRSFMTRRoo",
        "    oSSSSSMMRRoo",
        "    oSSShSMMRRooo",
        "    oSSShSMMRRMMoo",
        "    oSSShSMMRRMMMoo",
        "    oSSShSMMRRMMMoo",
        "    oSSShSMMRRMMoo",
        "    oSSSSSMMRRMMoo",
        "    oRRSSSMMRRMMoo",
        "    oRRFMMMMRRMMoo",
        "     oRRMMRRRMMoo",
        "     oRRMMRRRMMoo",
        "      oRRRRRMMoo",
        "      oTTTTMMoo",
        "      oTTTVMoo",
        "      oTVTMoo",
        "      oTVTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "      oTTTMo",
        "       oooo",
    ],
};
const KNIFE: Layer = Layer {
    anchor: (-6, -43),
    rows: &[
        "   E",
        "   EE",
        "   EZE",
        "   EZZE",
        "   EZZYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZZYYE",
        "   EZYYE",
        "   EZYYE",
        "  ooEEEEoo",
        " ooRRRRRRoo",
        "   oTTTTo",
        "   oTVVTo",
        "   oTTTTo",
        "   oTVVTo",
        "   oTTTTo",
        "   oTVVTo",
        "   oTTTTo",
        "   oTVVTo",
        "   oTTTTo",
        "    oRRRo",
        "     ooo",
    ],
};
const SHELL: Layer = Layer {
    anchor: (0, 0),
    rows: &[
        " ppp ", "pwwwp", "pwwwp", "pwwwp", "pwwwp", "pwwwp", "aaaaa", "aAAAa",
    ],
};
const RIFLE_MAGAZINE: Layer = Layer {
    anchor: (0, 0),
    rows: &[
        "RRRR", "oMMo", "oMTo", "oMTo", "oMTo", "oMTo", "oMTo", "oMTo", " oMTo", " oMTo", "  oMMo",
        "  oRRo",
    ],
};

fn palette(paint: u8) -> Option<[u8; 3]> {
    Some(match paint {
        b's' => [32, 55, 57],
        b'b' => [45, 72, 71],
        b'B' => [21, 35, 39],
        b'g' => [26, 29, 33],
        b'l' => [54, 57, 62],
        b'h' => [133, 143, 148],
        b'M' => [68, 78, 86],
        b'S' => [98, 112, 119],
        b'o' => [23, 27, 32],
        b'r' => [54, 63, 71],
        b'R' => [86, 93, 98],
        b'G' => [81, 61, 49],
        b'F' => [185, 214, 167],
        b'a' => [194, 153, 79],
        b'A' => [227, 184, 105],
        b'p' => [160, 99, 59],
        b'w' => [137, 76, 53],
        b'W' => [85, 49, 39],
        b'T' => [47, 58, 62],
        b'V' => [31, 41, 45],
        b'Q' => [81, 123, 113],
        b'E' => [159, 184, 190],
        b'Z' => [232, 238, 228],
        b'Y' => [132, 151, 157],
        _ => return None,
    })
}

fn draw(
    layer: &Layer,
    offset: (i32, i32),
    mirrored: bool,
    light: u8,
    pixel: &mut impl FnMut(i32, i32, [u8; 3]),
) {
    for (y, row) in layer.rows.iter().enumerate() {
        for (x, paint) in row.bytes().enumerate() {
            if let Some(mut color) = palette(paint) {
                color[0] = color[0].saturating_add(light);
                color[1] = color[1].saturating_add(light / 2);
                color[2] = color[2].saturating_add(light / 5);
                let x = layer.anchor.0 + x as i32;
                pixel(
                    offset.0 + if mirrored { -x } else { x },
                    offset.1 + layer.anchor.1 + y as i32,
                    color,
                );
            }
        }
    }
}

/// Project layers from the dominant hand toward the sight line.
#[derive(Clone, Copy)]
pub struct Perspective {
    pub grip_offset: f64,
    reach: f64,
    ads: f64,
}

impl Perspective {
    pub fn new(slot: u8, ads: f64) -> Self {
        let (offset, reach) = match slot {
            0 => (22.0, 37.0),
            1 => (27.0, 53.0),
            2 => (24.0, 43.0),
            _ => (29.0, 58.0),
        };
        Self {
            grip_offset: offset * (1.0 - ads),
            reach,
            ads,
        }
    }

    pub fn point(self, u: i32, v: i32) -> (f64, f64) {
        let v = f64::from(v);
        let depth = (-v / self.reach).clamp(0.0, 1.15);
        let taper = 1.0 - depth * 0.23;
        let x = f64::from(u) * taper - self.grip_offset * depth * 0.83;
        let y = v * (0.74 + 0.07 * self.ads) + depth * depth * self.reach * 0.12;
        (x, y)
    }
}

pub struct Pose {
    pub slot: u8,
    pub support: f64,
    pub reload_ticks: u8,
    pub reserve: u8,
    pub flash: f64,
    pub swing: u8,
    pub tick: u16,
}

pub fn draw_weapon(pose: Pose, pixel: &mut impl FnMut(i32, i32, [u8; 3])) {
    let (asset, muzzle, spread, support_reach) = match pose.slot {
        0 => (&PISTOL, -40, 5_i32, 0),
        1 => (&SHOTGUN, -55, 8, -10),
        2 => (&KNIFE, 0, 0, 0),
        _ => (&RIFLE, -60, 5, -13),
    };
    let light = (pose.flash * 42.0) as u8;
    let kick = match pose.slot {
        0 => (pose.flash * 4.0).round() as i32,
        1 => (pose.flash * 6.0).round() as i32,
        2 => -i32::from(pose.swing.min(12)) / 3,
        _ => (pose.flash * 2.0).round() as i32,
    };
    draw(&SLEEVE, (0, 1 + kick), true, light / 2, pixel);
    let reload = f64::from(pose.reload_ticks);
    let feed = if pose.reload_ticks == 0 {
        0
    } else {
        (reload * 0.08).sin().abs().mul_add(10.0, 0.0).round() as i32
    };
    let support_shift = ((1.0 - pose.support) * 20.0).round() as i32;
    if pose.slot != 2 && support_shift < 20 {
        let offset = (
            -feed - support_shift,
            support_reach + feed + support_shift + kick,
        );
        draw(&SLEEVE, offset, false, light / 2, pixel);
        draw(&GLOVE, offset, false, light / 2, pixel);
    }
    draw(&GLOVE, (3, kick), true, light / 2, pixel);
    draw(asset, (0, kick), false, light, pixel);

    let reload_part = match pose.slot {
        0 if (7..=36).contains(&pose.reload_ticks) => Some((&MAGAZINE, 36)),
        1 if (9..=48).contains(&pose.reload_ticks) => Some((&SHELL, 48)),
        3 if (8..=44).contains(&pose.reload_ticks) => Some((&RIFLE_MAGAZINE, 44)),
        _ => None,
    };
    if let Some((layer, start)) = reload_part {
        let elapsed = i32::from(start - pose.reload_ticks);
        let offset = (
            15 - elapsed / 4,
            -24 + elapsed.min(14) / 3 - (elapsed - 14).max(0) / 2,
        );
        draw(layer, offset, false, 0, pixel);
        if pose.slot != 1 && pose.reserve != 0 && elapsed > 13 {
            draw(&ROUND, (offset.0 + 1, offset.1 - 4), false, 0, pixel);
        }
    }
    if spread > 0 && pose.flash > 0.4 {
        let flare = i32::from(pose.tick % 3) - 1;
        for dy in -spread..=spread {
            for dx in -spread..=spread {
                if dx.abs() + dy.abs() <= spread + 1 && (dx.abs() <= 1 || dy.abs() <= 1) {
                    pixel(
                        dx + flare,
                        muzzle + dy + kick,
                        if dx.abs() + dy.abs() < 3 {
                            [255, 247, 192]
                        } else {
                            [255, 155, 62]
                        },
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixels(slot: u8, reload_ticks: u8, flash: f64, one_arm: bool) -> Vec<(i32, i32, [u8; 3])> {
        let mut pixels = Vec::new();
        draw_weapon(
            Pose {
                slot,
                support: if one_arm { 0.0 } else { 1.0 },
                reserve: 5,
                swing: 0,
                reload_ticks,
                flash,
                tick: 1,
            },
            &mut |x, y, rgb| {
                pixels.push((x, y, rgb));
            },
        );
        pixels
    }

    #[test]
    fn state_controls_flash_reload_layers_and_support_hand() {
        let idle = pixels(0, 0, 0.0, false);
        let sprint = pixels(0, 0, 0.0, true);
        let reload = pixels(0, 20, 0.0, false);
        let firing = pixels(0, 0, 0.8, false);
        assert!(sprint.len() < idle.len());
        assert!(reload.iter().any(|(_, _, rgb)| *rgb == [194, 153, 79]));
        assert!(!idle.iter().any(|(_, _, rgb)| *rgb == [255, 247, 192]));
        assert!(firing.iter().any(|(_, _, rgb)| *rgb == [255, 247, 192]));
        assert_eq!(idle, pixels(0, 0, 0.0, false));
    }
    #[test]
    fn silhouettes_are_distinct_and_knife_never_emits_a_flash() {
        let idle: Vec<_> = (0..4).map(|slot| pixels(slot, 0, 0.0, false)).collect();
        for (index, pose) in idle.iter().enumerate() {
            assert!(!pose.is_empty());
            for other in &idle[..index] {
                assert_ne!(pose, other);
            }
        }
        assert_eq!(idle[2], pixels(2, 20, 0.0, false));
        assert!(!pixels(2, 0, 0.8, false)
            .iter()
            .any(|(_, _, rgb)| *rgb == [255, 247, 192]));
    }
    #[test]
    fn projected_grip_and_muzzle_converge_on_ads_center() {
        for (slot, reach) in [(0, 37), (1, 53), (2, 43), (3, 58)] {
            let idle = Perspective::new(slot, 0.0);
            let aimed = Perspective::new(slot, 1.0);
            let muzzle = idle.point(0, -reach);
            assert!(muzzle.0 < 0.0 && muzzle.1 < 0.0 && muzzle.1 > -f64::from(reach));
            assert_eq!(aimed.grip_offset, 0.0);
            assert_eq!(aimed.point(0, -reach).0, 0.0);
        }
    }
}

/// CPU rasterizador del viewmodel experimental. Coordenadas: X derecha,
/// Y abajo, Z delante del ojo. La profundidad es independiente del mundo.
pub mod volume {
    type Point = [f32; 3];

    #[derive(Clone, Copy)]
    enum Grain {
        Metal,
        Wood,
        Fabric,
        Polymer,
    }

    impl Grain {
        fn sample(self, u: u8, v: u8) -> usize {
            usize::from(match self {
                Self::Metal => (u.wrapping_mul(3) ^ v.wrapping_mul(7)) & 3,
                Self::Wood => (u.wrapping_add(v >> 2)) & 3,
                Self::Fabric => ((u & 1) << 1) | (v & 1),
                Self::Polymer => (u ^ v.rotate_left(1)) & 3,
            })
        }
    }

    #[derive(Clone, Copy)]
    struct BoxPart {
        center: Point,
        half: Point,
        color: [u8; 3],
        taper: f32,
        grain: Grain,
    }

    const fn part(center: Point, half: Point, color: [u8; 3]) -> BoxPart {
        BoxPart {
            center,
            half,
            color,
            taper: 1.0,
            grain: Grain::Metal,
        }
    }

    const fn tapered(center: Point, half: Point, color: [u8; 3], taper: f32) -> BoxPart {
        BoxPart {
            taper,
            ..part(center, half, color)
        }
    }

    const fn surface(mut mesh: BoxPart, grain: Grain) -> BoxPart {
        mesh.grain = grain;
        mesh
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Weapon {
        Pistol,
        Shotgun,
        Knife,
        Rifle,
    }

    impl Weapon {
        pub fn from_slot(slot: u8) -> Option<Self> {
            match slot {
                0 => Some(Self::Pistol),
                1 => Some(Self::Shotgun),
                2 => Some(Self::Knife),
                3 => Some(Self::Rifle),
                _ => None,
            }
        }

        fn profile(self) -> Model {
            match self {
                Self::Pistol => Model {
                    mesh: &PISTOL,
                    support: [0.0; 3],
                    muzzle: Some(2.43),
                    cycle: 1,
                },
                Self::Shotgun => Model {
                    mesh: &SHOTGUN,
                    support: [0.0, 0.0, 0.58],
                    muzzle: Some(3.22),
                    cycle: 3,
                },
                Self::Knife => Model {
                    mesh: &KNIFE,
                    support: [0.0; 3],
                    muzzle: None,
                    cycle: usize::MAX,
                },
                Self::Rifle => Model {
                    mesh: &RIFLE,
                    support: [0.0, 0.01, 0.45],
                    muzzle: Some(3.32),
                    cycle: 1,
                },
            }
        }
    }

    struct Model {
        mesh: &'static [BoxPart],
        support: Point,
        muzzle: Option<f32>,
        cycle: usize,
    }

    const DARK_STEEL: [u8; 3] = [52, 67, 73];
    const BRIGHT_STEEL: [u8; 3] = [204, 218, 222];
    const POLYMER: [u8; 3] = [48, 57, 51];
    const WOOD: [u8; 3] = [119, 75, 48];

    // The common optical axis passes through these front and rear attachments.
    const fn sight(z: f32) -> [BoxPart; 4] {
        [
            part([0.0, 0.010, z], [0.026, 0.012, 0.045], [185, 214, 167]),
            part([-0.053, 0.010, 1.29], [0.022, 0.012, 0.036], [42, 54, 61]),
            part([0.053, 0.010, 1.29], [0.022, 0.012, 0.036], [42, 54, 61]),
            part([0.0, 0.025, 1.29], [0.075, 0.008, 0.036], [42, 54, 61]),
        ]
    }

    const SHOTGUN: [BoxPart; 12] = {
        let [front, left, right, base] = sight(2.91);
        [
            tapered([0.0, 0.145, 1.63], [0.151, 0.085, 0.46], DARK_STEEL, 0.82),
            part([0.0, 0.077, 2.44], [0.048, 0.047, 0.71], [86, 103, 109]),
            part([0.0, 0.181, 2.36], [0.040, 0.036, 0.60], DARK_STEEL),
            surface(
                tapered([0.0, 0.197, 2.12], [0.133, 0.065, 0.30], WOOD, 0.86),
                Grain::Wood,
            ),
            surface(
                tapered([0.0, 0.208, 1.11], [0.104, 0.111, 0.29], WOOD, 0.70),
                Grain::Wood,
            ),
            part([0.0, 0.052, 2.91], [0.034, 0.023, 0.07], DARK_STEEL),
            part([0.0, 0.163, 1.32], [0.118, 0.052, 0.105], [84, 93, 91]),
            surface(
                tapered([0.0, 0.221, 0.86], [0.108, 0.116, 0.035], POLYMER, 0.79),
                Grain::Polymer,
            ),
            front,
            left,
            right,
            base,
        ]
    };
    const RIFLE: [BoxPart; 14] = {
        let [front, left, right, base] = sight(2.89);
        [
            tapered([0.0, 0.148, 1.70], [0.139, 0.091, 0.43], DARK_STEEL, 0.93),
            part([0.0, 0.078, 1.76], [0.103, 0.032, 0.44], [85, 99, 104]),
            surface(
                tapered([0.0, 0.11, 2.42], [0.116, 0.070, 0.36], POLYMER, 0.75),
                Grain::Polymer,
            ),
            part([0.0, 0.089, 2.97], [0.035, 0.035, 0.28], DARK_STEEL),
            part([0.0, 0.089, 3.27], [0.055, 0.054, 0.07], DARK_STEEL),
            tapered(
                [0.0, 0.271, 1.90],
                [0.077, 0.111, 0.105],
                [72, 86, 78],
                0.74,
            ),
            tapered([0.0, 0.262, 1.37], [0.080, 0.116, 0.10], POLYMER, 0.82),
            part([0.0, 0.049, 2.88], [0.037, 0.025, 0.075], DARK_STEEL),
            tapered([0.0, 0.129, 1.13], [0.073, 0.049, 0.20], DARK_STEEL, 0.88),
            surface(
                tapered([0.0, 0.171, 0.96], [0.081, 0.074, 0.091], POLYMER, 0.62),
                Grain::Polymer,
            ),
            front,
            left,
            right,
            base,
        ]
    };
    const KNIFE: [BoxPart; 6] = [
        surface(
            tapered([0.0, 0.262, 1.37], [0.052, 0.047, 0.25], POLYMER, 0.80),
            Grain::Polymer,
        ),
        part([0.0, 0.255, 1.65], [0.095, 0.024, 0.041], DARK_STEEL),
        tapered([0.0, 0.249, 1.96], [0.074, 0.015, 0.31], BRIGHT_STEEL, 0.65),
        tapered([0.0, 0.249, 2.40], [0.048, 0.010, 0.13], BRIGHT_STEEL, 0.04),
        tapered(
            [0.0, 0.239, 1.94],
            [0.046, 0.012, 0.27],
            [151, 172, 181],
            0.68,
        ),
        tapered([0.0, 0.257, 1.15], [0.057, 0.049, 0.035], DARK_STEEL, 0.83),
    ];

    const PISTOL: [BoxPart; 12] = [
        part([0.0, 0.125, 1.69], [0.125, 0.074, 0.52], [75, 89, 95]),
        part([0.0, 0.063, 1.78], [0.112, 0.045, 0.54], [108, 128, 136]),
        part([0.0, 0.092, 2.33], [0.09, 0.058, 0.025], [64, 76, 83]),
        surface(
            tapered([0.0, 0.248, 1.29], [0.096, 0.139, 0.131], WOOD, 0.82),
            Grain::Wood,
        ),
        tapered([0.0, 0.383, 1.285], [0.092, 0.021, 0.124], DARK_STEEL, 0.82),
        part([0.0, 0.113, 1.57], [0.131, 0.018, 0.085], [83, 101, 103]),
        part([0.0, 0.124, 1.31], [0.144, 0.023, 0.075], DARK_STEEL),
        tapered(
            [0.0, 0.093, 2.23],
            [0.117, 0.048, 0.079],
            [79, 96, 104],
            0.76,
        ),
        part([0.0, 0.010, 2.18], [0.018, 0.012, 0.045], [185, 214, 167]),
        // A cutout between two posts leaves the front sight visible at full ADS.
        part([-0.053, 0.010, 1.29], [0.022, 0.012, 0.036], [42, 54, 61]),
        part([0.053, 0.010, 1.29], [0.022, 0.012, 0.036], [42, 54, 61]),
        part([0.0, 0.025, 1.29], [0.075, 0.008, 0.036], [42, 54, 61]),
    ];
    const HANDS: [BoxPart; 4] = [
        surface(
            tapered(
                [0.083, 0.307, 1.23],
                [0.089, 0.081, 0.127],
                [64, 69, 72],
                0.72,
            ),
            Grain::Fabric,
        ),
        surface(
            tapered(
                [0.20, 0.449, 0.95],
                [0.134, 0.128, 0.25],
                [36, 84, 79],
                0.67,
            ),
            Grain::Fabric,
        ),
        surface(
            tapered(
                [-0.105, 0.303, 1.48],
                [0.082, 0.077, 0.15],
                [58, 67, 69],
                0.76,
            ),
            Grain::Fabric,
        ),
        surface(
            tapered(
                [-0.24, 0.454, 1.10],
                [0.125, 0.124, 0.28],
                [33, 68, 71],
                0.65,
            ),
            Grain::Fabric,
        ),
    ];

    #[derive(Clone, Copy)]
    pub struct Pose {
        pub weapon: Weapon,
        pub swing: f32,
        pub guard: bool,
        pub ads: f32,
        pub sprint: f32,
        pub sliding: bool,
        pub recoil: f32,
        pub shake: f32,
        pub reload: u8,
        pub switching: u8,
        pub motion: [f32; 2],
    }

    #[derive(Clone, Copy)]
    struct Transform {
        shift: Point,
        yaw: (f32, f32),
        roll: (f32, f32),
    }

    impl Transform {
        fn direction(self, [x, y, z]: Point) -> Point {
            let (ys, yc) = self.yaw;
            let (rs, rc) = self.roll;
            let rx = x * rc - y * rs;
            [rx * yc + z * ys, x * rs + y * rc, z * yc - rx * ys]
        }

        fn apply(self, [x, y, z]: Point) -> Point {
            let (ys, yc) = self.yaw;
            let (rs, rc) = self.roll;
            let rx = x * rc - y * rs;
            let ry = x * rs + y * rc;
            let relative = z - 1.3;
            [
                rx * yc + relative * ys + self.shift[0],
                ry + self.shift[1],
                1.3 + relative * yc - rx * ys + self.shift[2],
            ]
        }
    }

    struct ReloadPose {
        lift: f32,
        roll: f32,
        prop: Option<BoxPart>,
        reach: f32,
    }

    fn reload_pose(weapon: Weapon, remaining: u8) -> ReloadPose {
        let (duration, lift, roll) = match weapon {
            Weapon::Pistol => (45, 0.14, 0.28),
            Weapon::Shotgun => (60, 0.27, -0.16),
            Weapon::Rifle => (54, 0.21, 0.34),
            Weapon::Knife => (1, 0.0, 0.0),
        };
        let progress = f32::from(duration - remaining.min(duration)) / f32::from(duration);
        let envelope = (std::f32::consts::PI * progress).sin().max(0.0);
        let prop = if (0.16..0.82).contains(&progress) && weapon != Weapon::Knife {
            let t = ((progress - 0.16) / 0.66).clamp(0.0, 1.0);
            Some(match weapon {
                Weapon::Shotgun => tapered(
                    [-0.21 + 0.11 * t, 0.36 - 0.16 * t, 2.07],
                    [0.036, 0.036, 0.084],
                    [155, 86, 54],
                    0.84,
                ),
                Weapon::Rifle => tapered(
                    [-0.22 + 0.14 * t, 0.54 - 0.25 * t, 1.85],
                    [0.070, 0.119, 0.094],
                    POLYMER,
                    0.78,
                ),
                _ => part(
                    [-0.18 + 0.12 * t, 0.48 - 0.18 * t, 1.34],
                    [0.057, 0.113, 0.064],
                    DARK_STEEL,
                ),
            })
        } else {
            None
        };
        let reach = if prop.is_some() {
            let enter = ((progress - 0.16) / 0.15).clamp(0.0, 1.0);
            let leave = ((0.82 - progress) / 0.15).clamp(0.0, 1.0);
            let t = enter.min(leave);
            t * t * (3.0 - 2.0 * t)
        } else {
            0.0
        };
        ReloadPose {
            reach,
            lift: envelope * lift,
            roll: envelope * roll,
            prop,
        }
    }

    fn root(pose: &Pose) -> Transform {
        let knife = pose.weapon == Weapon::Knife;
        let hip = if knife { 1.0 } else { 1.0 - pose.ads };
        let attack = if knife { pose.swing } else { 0.0 };
        let guard = if knife && pose.guard { 1.0 } else { 0.0 };
        let reload = reload_pose(pose.weapon, pose.reload);
        let switching = (std::f32::consts::PI * f32::from(pose.switching) / 15.0).sin();
        let (hip_yaw, hip_drop) = match pose.weapon {
            Weapon::Pistol => (-0.18, 0.16),
            Weapon::Shotgun => (-0.22, 0.17),
            Weapon::Rifle => (-0.14, 0.14),
            Weapon::Knife => (-0.26, 0.13),
        };
        let roll = if pose.sliding {
            0.35
        } else {
            -0.42 * pose.sprint
        };
        Transform {
            shift: [
                hip * (0.36 + 0.19 * pose.sprint + pose.motion[0]) + pose.shake
                    - attack * 0.42
                    - guard * 0.17,
                hip * (hip_drop + pose.motion[1]) + reload.lift + 0.27 * switching
                    - pose.recoil * 0.04
                    - attack * 0.24
                    - guard * 0.16,
                -pose.recoil * 0.07 + attack * 0.12,
            ],
            yaw: (hip * (hip_yaw - 0.19 * pose.sprint) - attack * 0.53 - guard * 0.25).sin_cos(),
            roll: (roll + reload.roll + attack * 0.40 - guard * 0.33).sin_cos(),
        }
    }

    pub(crate) const FACES: [[usize; 4]; 6] = [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ];
    const SHADE: [f32; 6] = [0.80, 0.63, 1.12, 0.58, 0.71, 0.94];

    const NEAR: f32 = 0.15;

    #[derive(Clone, Copy)]
    struct Projection {
        center: [f32; 2],
        focal: f32,
    }

    impl Projection {
        fn new(width: usize, height: usize, step: usize) -> Self {
            let scale = 1.0 / step as f32;
            Self {
                center: [width as f32 * 0.5 * scale, height as f32 * 0.5 * scale],
                focal: height as f32 * 0.84 * scale,
            }
        }

        fn project(self, point: Point) -> Point {
            let inverse = point[2].recip();
            [
                self.center[0] + point[0] * self.focal * inverse,
                self.center[1] + point[1] * self.focal * inverse,
                inverse,
            ]
        }
    }

    fn clip_near(triangle: [Point; 3]) -> ([Point; 4], usize) {
        let mut output = [[0.0; 3]; 4];
        let mut count = 0;
        let mut previous = triangle[2];
        for next in triangle {
            let inside = next[2] >= NEAR;
            if inside != (previous[2] >= NEAR) {
                let t = (NEAR - previous[2]) / (next[2] - previous[2]);
                output[count] = [
                    previous[0] + t * (next[0] - previous[0]),
                    previous[1] + t * (next[1] - previous[1]),
                    NEAR,
                ];
                count += 1;
            }
            if inside {
                output[count] = next;
                count += 1;
            }
            previous = next;
        }
        (output, count)
    }

    fn edge(a: Point, b: Point, x: f32, y: f32) -> f32 {
        (x - a[0]) * (b[1] - a[1]) - (y - a[1]) * (b[0] - a[0])
    }

    struct Raster<'a, F> {
        size: (usize, usize),
        depth: &'a mut [f32],
        projection: Projection,
        pixel: F,
    }

    impl<F: FnMut(usize, usize, [u8; 3])> Raster<'_, F> {
        fn triangle(&mut self, [a, b, c]: [Point; 3], color: [u8; 3], grain: Grain) {
            let shades =
                [0, 3, 6, 10].map(|offset| color.map(|channel| channel.saturating_sub(offset)));
            self.triangle_shaded([a, b, c], |w, _| {
                shades[grain.sample((w[1] * 12.0) as u8, (w[2] * 12.0) as u8)]
            });
        }

        fn triangle_shaded(
            &mut self,
            [a, b, c]: [Point; 3],
            shade: impl Fn([f32; 3], f32) -> [u8; 3],
        ) {
            let area = edge(a, b, c[0], c[1]);
            if area.abs() < 0.001 {
                return;
            }
            let extent = |axis: usize, limit: usize| {
                let low = a[axis]
                    .min(b[axis])
                    .min(c[axis])
                    .floor()
                    .clamp(0.0, limit as f32);
                let high = a[axis]
                    .max(b[axis])
                    .max(c[axis])
                    .ceil()
                    .clamp(0.0, limit as f32);
                low as usize..high as usize
            };
            let xs = extent(0, self.size.0);
            for y in extent(1, self.size.1) {
                for x in xs.clone() {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let w = [
                        edge(b, c, px, py) / area,
                        edge(c, a, px, py) / area,
                        edge(a, b, px, py) / area,
                    ];
                    if w.iter().any(|&value| value < 0.0) {
                        continue;
                    }
                    let inverse = w[0] * a[2] + w[1] * b[2] + w[2] * c[2];
                    let index = y * self.size.0 + x;
                    if inverse > self.depth[index] {
                        self.depth[index] = inverse;
                        (self.pixel)(x, y, shade(w, inverse));
                    }
                }
            }
        }

        fn mesh(&mut self, part: BoxPart, root: Transform, light: f32) {
            let vertices: [Point; 8] = std::array::from_fn(|index| {
                root.apply(std::array::from_fn(|axis| {
                    let taper = if axis < 2 && index & 4 != 0 {
                        part.taper
                    } else {
                        1.0
                    };
                    part.center[axis]
                        + part.half[axis]
                            * taper
                            * if index & (1 << axis) == 0 { -1.0 } else { 1.0 }
                }))
            });
            let all_visible = vertices.iter().all(|p| p[2] >= NEAR);
            let projected = if all_visible {
                vertices.map(|point| self.projection.project(point))
            } else {
                [[0.0; 3]; 8]
            };
            for (face, shade) in FACES.into_iter().zip(SHADE) {
                let tint = part
                    .color
                    .map(|c| (f32::from(c) * shade + light).min(255.0) as u8);
                let [a, b, c, d] = face;
                for indices in [[a, b, c], [a, c, d]] {
                    if all_visible {
                        self.triangle(indices.map(|index| projected[index]), tint, part.grain);
                    } else {
                        let (polygon, count) = clip_near(indices.map(|index| vertices[index]));
                        for i in 2..count {
                            self.triangle(
                                [polygon[0], polygon[i - 1], polygon[i]]
                                    .map(|point| self.projection.project(point)),
                                tint,
                                part.grain,
                            );
                        }
                    }
                }
            }
        }
    }

    /// Draw the isolated anatomy preview through the production viewmodel rasterizer.
    pub fn draw_anatomy(
        rgb: &mut [u8],
        size: (usize, usize),
        depth: &mut Vec<f32>,
        vertices: &[crate::anatomy::Vertex],
        view: [f32; 2],
        mirrored: bool,
    ) {
        let (width, height) = size;
        depth.resize(width * height, 0.0);
        depth.fill(0.0);
        let projection = Projection::new(width, height, 1);
        let mut raster = Raster {
            size,
            depth,
            projection,
            pixel: |x, y, color| hybrid_pixel(rgb, width, x, y, color),
        };
        let mesh = crate::anatomy::founder_mesh();
        assert_eq!(vertices.len(), mesh.vertices.len());
        let (sy, cy) = view[0].sin_cos();
        let (sx, cx) = view[1].sin_cos();
        let mirror = if mirrored { -1.0 } else { 1.0 };
        let orient = |[x, y, z]: Point| {
            let x = x * mirror;
            let a = sy * x + cy * z;
            [cy * x - sy * z, -cx * y + sx * a, sx * y + cx * a]
        };
        for &indices in &mesh.triangles {
            let verts = indices.map(|i| vertices[usize::from(i)]);
            let direction = orient(std::array::from_fn(|axis| {
                verts.iter().map(|vertex| vertex.normal[axis]).sum::<f32>() / 3.0
            }));
            let tint = if verts[0].position[2] < 0.0 {
                [178, 125, 101]
            } else {
                [165, 112, 84]
            };
            let light = (0.57 + 0.35 * (-direction[2] - 0.3 * direction[0] - 0.25 * direction[1]))
                .clamp(0.32, 1.0);
            let color = tint.map(|c| (c as f32 * light) as u8);
            let points = verts.map(|vertex| {
                let [x, y, z] = orient(vertex.position);
                projection.project([x, y, z + 2.55])
            });
            raster.triangle(points, color, Grain::Polymer);
        }
    }

    fn hybrid_pixel(rgb: &mut [u8], width: usize, x: usize, y: usize, color: [u8; 3]) {
        let index = (y * width + x) * 3;
        rgb[index..index + 3].copy_from_slice(&color);
    }

    fn draw_baked_hand(
        raster: &mut Raster<'_, impl FnMut(usize, usize, [u8; 3])>,
        hands: &mut crate::runtime_anatomy::HandBuffers,
        root: Transform,
        anchor: Point,
        left: bool,
        curl: f32,
        flash: f32,
    ) {
        use crate::runtime_anatomy::{asset, texel};
        let data = asset();
        let start = std::time::Instant::now();
        hands.skin(curl);
        let side = if left { -1.0 } else { 1.0 };
        hands.projected.clear();
        // Asset axes are across the palm, toward the fingers, and dorsal.
        // Position the wrist down and rearward while the fingers wrap inward.
        hands.projected.extend(hands.posed.iter().map(|v| {
            let [x, y, z] = v.position;
            let point = hand_point(root, anchor, side, [x, y, z]);
            if point[2] >= NEAR {
                raster.projection.project(point)
            } else {
                [0.; 3]
            }
        }));
        hands.times[0] += start.elapsed();
        let start = std::time::Instant::now();
        for &face in &data.faces {
            let indices = face.map(usize::from);
            let projected = indices.map(|i| hands.projected[i]);
            if projected.iter().any(|p| p[2] == 0.) {
                continue;
            }
            let uv = indices.map(|i| data.vertices[i].uv);
            let normals = indices.map(|i| hands.posed[i].normal);
            let light = normals
                .map(|n| (0.77 + 0.17 * n[2] + 0.08 * n[1] - 0.08 * n[0] * side).clamp(0.50, 1.0));
            let reciprocal = projected.map(|p| p[2]);
            raster.triangle_shaded(projected, |weights, depth| {
                let w = std::array::from_fn::<_, 3, _>(|i| weights[i] * reciprocal[i] / depth);
                let u = w[0] * uv[0][0] + w[1] * uv[1][0] + w[2] * uv[2][0];
                let v = w[0] * uv[0][1] + w[1] * uv[1][1] + w[2] * uv[2][1];
                let light = w[0] * light[0] + w[1] * light[1] + w[2] * light[2];
                texel(u, v).map(|x| (f32::from(x) * light + flash * 0.35).min(255.) as u8)
            });
        }
        hands.times[1] += start.elapsed();
    }

    #[cfg(test)]
    pub fn draw(
        rgb: &mut [u8],
        width: usize,
        view_height: usize,
        depth: &mut Vec<f32>,
        pose: Pose,
    ) {
        draw_preview(rgb, width, view_height, depth, None, pose);
    }

    pub(crate) fn draw_preview(
        rgb: &mut [u8],
        width: usize,
        view_height: usize,
        depth: &mut Vec<f32>,
        hands: Option<&mut crate::runtime_anatomy::HandBuffers>,
        pose: Pose,
    ) {
        let step = (width / 160).max(1);
        let size = (width.div_ceil(step), view_height.div_ceil(step));
        depth.resize(size.0 * size.1, 0.0);
        depth.fill(0.0);
        let pixel = |x: usize, y: usize, color: [u8; 3]| {
            for py in y * step..((y + 1) * step).min(view_height) {
                for px in x * step..((x + 1) * step).min(width) {
                    let offset = (py * width + px) * 3;
                    rgb[offset..offset + 3].copy_from_slice(&color);
                }
            }
        };
        let mut raster = Raster {
            size,
            depth,
            projection: Projection::new(width, view_height, step),
            pixel,
        };
        let transform = root(&pose);
        let model = pose.weapon.profile();
        let reload = reload_pose(pose.weapon, pose.reload);
        let light = pose.recoil * 48.0;
        if let Some(hands) = hands {
            hands.times.fill(std::time::Duration::ZERO);
            visit_hands(&pose, |anchor, left, curl| {
                draw_baked_hand(&mut raster, hands, transform, anchor, left, curl, light);
            });
        } else {
            for (index, mut hand) in HANDS.into_iter().enumerate() {
                if index >= 2 && (pose.sprint > 0.65 || pose.sliding || model.muzzle.is_none()) {
                    continue;
                }
                if index >= 2 {
                    for (center, offset) in hand.center.iter_mut().zip(model.support) {
                        *center += offset;
                    }
                    if let Some(prop) = reload.prop {
                        let grip = if index == 2 {
                            [-0.04, 0.07, -0.06]
                        } else {
                            [-0.13, 0.20, -0.31]
                        };
                        for ((center, position), offset) in
                            hand.center.iter_mut().zip(prop.center).zip(grip)
                        {
                            *center += (position + offset - *center) * reload.reach;
                        }
                    }
                }
                raster.mesh(hand, transform, light * 0.55);
                if index % 2 == 0 {
                    let [x, y, z] = hand.center;
                    let cuff = tapered(
                        [x, y + 0.075, z - 0.11],
                        [0.082, 0.075, 0.094],
                        [31, 56, 57],
                        0.83,
                    );
                    raster.mesh(surface(cuff, Grain::Fabric), transform, light * 0.45);
                    let sign = if index == 0 { -1.0 } else { 1.0 };
                    let fingers = tapered(
                        [x + sign * 0.052, y - 0.023, z + 0.088],
                        [0.042, 0.051, 0.087],
                        [70, 77, 78],
                        0.69,
                    );
                    raster.mesh(surface(fingers, Grain::Fabric), transform, light * 0.52);
                }
            }
        }
        visit_weapon(&pose, |part, light| raster.mesh(part, transform, light));
    }

    fn hand_point(root: Transform, anchor: Point, side: f32, [x, y, z]: Point) -> Point {
        root.apply([
            anchor[0] + side * (x * 0.27 + z * 0.27 - y * 0.14),
            anchor[1] + (-z * 0.30 - y * 0.34),
            anchor[2] + y * 0.42 + x * 0.08,
        ])
    }

    fn visit_hands(pose: &Pose, mut emit: impl FnMut(Point, bool, f32)) {
        let model = pose.weapon.profile();
        let reload = reload_pose(pose.weapon, pose.reload);
        emit(HANDS[0].center, false, 0.73);
        if pose.sprint <= 0.65 && !pose.sliding && model.muzzle.is_some() {
            let mut anchor = HANDS[2].center;
            for (pos, offset) in anchor.iter_mut().zip(model.support) {
                *pos += offset;
            }
            if let Some(prop) = reload.prop {
                for ((pos, target), offset) in
                    anchor.iter_mut().zip(prop.center).zip([-0.04, 0.07, -0.06])
                {
                    *pos += (target + offset - *pos) * reload.reach;
                }
            }
            emit(anchor, true, 0.59 - 0.24 * reload.reach);
        }
    }

    fn visit_weapon(pose: &Pose, mut emit: impl FnMut(BoxPart, f32)) {
        let model = pose.weapon.profile();
        let reload = reload_pose(pose.weapon, pose.reload);
        let light = pose.recoil * 48.0;
        for (index, mut gun) in model.mesh.iter().copied().enumerate() {
            if pose.weapon == Weapon::Rifle && index == 5 && reload.prop.is_some() {
                continue;
            }
            if index == model.cycle {
                gun.center[2] -= pose.recoil * 0.10;
            }
            emit(gun, light);
        }
        if let Some(prop) = reload.prop {
            emit(prop, 0.0);
        }
        if let Some(z) = model.muzzle.filter(|_| pose.recoil > 0.50) {
            let spread = if pose.weapon == Weapon::Shotgun {
                0.22
            } else {
                0.15
            };
            let flash = tapered([0.0, 0.085, z], [spread, 0.105, 0.085], [253, 165, 56], 0.2);
            emit(flash, 45.0);
        }
    }

    /// CPU skinning and pose reuse for the GPU preview. The posed vertex stream
    /// is retained between frames. Geometry, UVs and materials are unchanged.
    #[derive(Default)]
    pub struct GpuViewmodel {
        hands: crate::runtime_anatomy::HandBuffers,
        pub vertices: Vec<[f32; 12]>,
        ascension_equip: Option<(usize, u64)>,
    }

    impl GpuViewmodel {
        pub fn capacity() -> usize {
            6 * crate::runtime_anatomy::asset().faces.len()
                + 36 * (Weapon::Pistol.profile().mesh.len() + 2)
        }

        pub fn skin_rgb() -> &'static [u8] {
            crate::runtime_anatomy::skin_rgb()
        }

        pub fn prepare(&mut self, pose: Pose) {
            self.prepare_inner(pose);
        }

        pub fn reserve_for_ascension(&mut self) -> Result<usize, &'static str> {
            let models = ascension_models()?;
            let max_vertices = models.iter().map(Vec::len).max().unwrap_or(0);
            let hands = ascension_hands()?;
            Ok(Self::capacity().max(hands.faces.len() * 6) + max_vertices + 2048)
        }

        pub fn prepare_ascension(
            &mut self,
            pose: Pose,
            tick: u64,
            moving: bool,
            height: u16,
            slide_ticks: u8,
            contact_light: f32,
            shot_light: f32,
            flash: f32,
        ) -> Result<(), &'static str> {
            self.prepare_ascension_with_mp5(
                pose,
                tick,
                moving,
                height,
                slide_ticks,
                contact_light,
                shot_light,
                flash,
                false,
            )
        }

        pub fn mp5_vertex_count() -> Result<usize, &'static str> {
            Ok(mp5_model()?.len())
        }

        pub fn prepare_ascension_with_mp5(
            &mut self,
            pose: Pose,
            tick: u64,
            moving: bool,
            height: u16,
            slide_ticks: u8,
            contact_light: f32,
            shot_light: f32,
            flash: f32,
            mp5: bool,
        ) -> Result<(), &'static str> {
            let slot = match pose.weapon {
                Weapon::Pistol => 0,
                Weapon::Shotgun => 1,
                Weapon::Knife => 2,
                Weapon::Rifle => 3,
            };
            let models = ascension_models()?;
            let hands = ascension_hands()?;
            let mut transform = root(&pose);
            if self
                .ascension_equip
                .is_none_or(|(equipped, _)| equipped != slot)
            {
                self.ascension_equip = Some((slot, tick));
            }
            let elapsed_since_equip = tick.saturating_sub(self.ascension_equip.unwrap().1);
            let offset = ascension_offset(
                slot,
                &pose,
                tick,
                moving,
                height,
                slide_ticks,
                elapsed_since_equip,
            );
            for (position, adjustment) in transform.shift.iter_mut().zip(offset) {
                *position += adjustment;
            }
            let correction = ascension_alignment(slot, pose.ads);
            transform.shift[0] += correction[0];
            transform.shift[1] += correction[1];
            self.vertices.clear();
            let mp5 = mp5 && slot == 3;
            hands.draw(slot, &pose, transform, mp5, &mut self.vertices);
            for vertex in &mut self.vertices {
                vertex[7] = shot_light;
            }
            if mp5 {
                for &[x, y, z, nx, ny, nz, r, g, b] in mp5_model()? {
                    let [x, y, z] = transform.apply([x, y, z]);
                    let [nx, ny, nz] = transform.direction([nx, ny, nz]);
                    self.vertices.push([
                        x,
                        y,
                        z,
                        shot_light,
                        contact_light,
                        r,
                        g,
                        b,
                        9.,
                        nx,
                        ny,
                        nz,
                    ]);
                }
            } else {
                for &[x, y, z, u, v, nx, ny, nz] in &models[slot] {
                    let [x, y, z] = transform.apply([x, y, z]);
                    let [nx, ny, nz] = transform.direction([nx, ny, nz]);
                    self.vertices.push([
                        x,
                        y,
                        z,
                        u,
                        v,
                        pose.recoil,
                        contact_light,
                        shot_light,
                        5. + slot as f32,
                        nx,
                        ny,
                        nz,
                    ]);
                }
            }
            if slot != 2 && flash > 0.08 {
                // Place the plume beyond the barrel in the same depth space
                // as the weapon and hands. The iron sights can occlude it.
                let muzzle = transform.apply(if mp5 {
                    [0., 0.168, 2.73]
                } else {
                    [
                        0.,
                        [0.085, 0.11, 0., 0.14][slot],
                        [2.36, 3.01, 0., 3.26][slot],
                    ]
                });
                if muzzle[2] > 0.15 {
                    let size = [0.115, 0.178, 0., 0.150][slot] * flash.sqrt();
                    for [u, v] in [
                        [-1., -1.],
                        [1., -1.],
                        [1., 1.],
                        [-1., -1.],
                        [1., 1.],
                        [-1., 1.],
                    ] {
                        self.vertices.push([
                            muzzle[0] + u * size,
                            muzzle[1] + (v * 1.25 - [0.62, 0.62, 0., 1.05][slot]) * size,
                            muzzle[2],
                            u,
                            v,
                            flash,
                            slot as f32,
                            0.,
                            4.,
                            0.,
                            0.,
                            0.,
                        ]);
                    }
                }
            }
            Ok(())
        }

        fn prepare_inner(&mut self, pose: Pose) {
            self.vertices.clear();
            let transform = root(&pose);
            let asset = crate::runtime_anatomy::asset();
            visit_hands(&pose, |anchor, left, curl| {
                let side = if left { -1. } else { 1. };
                self.hands.skin(curl);
                for face in &asset.faces {
                    for &i in face {
                        let i = usize::from(i);
                        let v = self.hands.posed[i];
                        let [x, y, z] = hand_point(transform, anchor, side, v.position);
                        let [u, w] = asset.vertices[i].uv;
                        let [nx, ny, nz] = v.normal;
                        let light =
                            (0.77 + 0.17 * nz + 0.08 * ny - 0.08 * nx * side).clamp(0.50, 1.0);
                        self.vertices.push([
                            x,
                            y,
                            z,
                            u,
                            w,
                            light,
                            pose.recoil * 48. * 0.35 / 255.,
                            0.,
                            0.,
                            0.,
                            0.,
                            0.,
                        ]);
                    }
                }
            });
            visit_weapon(&pose, |part, light| {
                let corners: [Point; 8] = std::array::from_fn(|i| {
                    transform.apply(std::array::from_fn(|axis| {
                        let taper = if axis < 2 && i & 4 != 0 {
                            part.taper
                        } else {
                            1.
                        };
                        part.center[axis]
                            + part.half[axis] * taper * if i & (1 << axis) == 0 { -1. } else { 1. }
                    }))
                });
                for ([a, b, c, d], shade) in FACES.into_iter().zip(SHADE) {
                    let [r, g, b_color] = part
                        .color
                        .map(|c| (f32::from(c) * shade + light).min(255.) / 255.);
                    for tri in [[a, b, c], [a, c, d]] {
                        for (i, uv) in tri.into_iter().zip([[0., 0.], [1., 0.], [0., 1.]]) {
                            let [x, y, z] = corners[i];
                            self.vertices.push([
                                x,
                                y,
                                z,
                                uv[0],
                                uv[1],
                                r,
                                g,
                                b_color,
                                1. + part.grain as u8 as f32,
                                0.,
                                0.,
                                0.,
                            ]);
                        }
                    }
                }
            });
        }
    }

    type AscensionVertex = [f32; 8];
    struct AscensionHands {
        poses: [Vec<AscensionVertex>; 3],
        faces: Vec<[usize; 3]>,
    }

    fn read_f32(data: &[u8], offset: usize) -> f32 {
        f32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
    }

    fn ascension_hands() -> Result<&'static AscensionHands, &'static str> {
        static HANDS: std::sync::OnceLock<Result<AscensionHands, &'static str>> =
            std::sync::OnceLock::new();
        HANDS
            .get_or_init(|| {
                let data = include_bytes!("../assets/gpu/full-arsenal-hands.awh");
                if data.get(..4) != Some(b"AWH1") || data.len() < 12 {
                    return Err("invalid AWH header");
                }
                let count = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
                let faces = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
                if !(1..=20_000).contains(&count)
                    || !(1..=20_000).contains(&faces)
                    || data.len() != 12 + count * 32 * 3 + faces * 6
                {
                    return Err("invalid AWH lengths");
                }
                let poses = std::array::from_fn(|i| {
                    data[12 + i * count * 32..12 + (i + 1) * count * 32]
                        .chunks_exact(32)
                        .map(|v| std::array::from_fn(|j| read_f32(v, j * 4)))
                        .collect::<Vec<AscensionVertex>>()
                });
                let faces = data[12 + count * 32 * 3..]
                    .chunks_exact(6)
                    .map(|face| {
                        std::array::from_fn(|i| {
                            u16::from_le_bytes([face[i * 2], face[i * 2 + 1]]) as usize
                        })
                    })
                    .collect::<Vec<_>>();
                if poses.iter().flatten().flatten().any(|f| !f.is_finite())
                    || faces.iter().flatten().any(|&index| index >= count)
                {
                    return Err("invalid AWH vertex or index");
                }
                Ok(AscensionHands { poses, faces })
            })
            .as_ref()
            .map_err(|err| *err)
    }

    impl AscensionHands {
        fn draw(
            &self,
            slot: usize,
            pose: &Pose,
            transform: Transform,
            mp5: bool,
            vertices: &mut Vec<[f32; 12]>,
        ) {
            let data = include_bytes!("../assets/gpu/full-arsenal-anchors.aac");
            for side in 0..2 {
                if side == 1 && (slot == 2 || pose.sliding || pose.sprint > 0.65) {
                    continue;
                }
                let offset = 4 + (slot * 2 + side) * 48;
                let mut affine: [f32; 12] = std::array::from_fn(|i| read_f32(data, offset + i * 4));
                if mp5 {
                    let shift = if side == 0 {
                        [-0.16, 0.23, -0.13]
                    } else {
                        let reach = reload_pose(pose.weapon, pose.reload).reach;
                        [0.09 - reach * 0.04, 0.14 - reach * 0.30, -0.15 - reach * 0.11]
                    };
                    for (position, offset) in affine[9..].iter_mut().zip(shift) {
                        *position += offset;
                    }
                }
                let grip = if side == 0 {
                    0.68 + pose.ads * 0.25
                } else {
                    0.51 + pose.ads * 0.36
                };
                let grip =
                    (grip - (if pose.reload != 0 { 0.24 } else { 0.0 })).clamp(0.0, 1.0) * 2.0;
                let low = (grip as usize).min(1);
                let mix = grip - low as f32;
                for face in &self.faces {
                    for &index in face {
                        let a = self.poses[low][index];
                        let b = self.poses[low + 1][index];
                        let v: AscensionVertex =
                            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * mix);
                        let p: Point = std::array::from_fn(|i| {
                            affine[9 + i]
                                + affine[i * 3] * v[0]
                                + affine[i * 3 + 1] * v[1]
                                + affine[i * 3 + 2] * v[2]
                        });
                        let [x, y, z] = transform.apply([p[0], -p[2], p[1]]);
                        let light = (0.77 + 0.17 * v[7] + 0.08 * v[6]).clamp(0.5, 1.0);
                        vertices.push([
                            x,
                            y,
                            z,
                            v[3],
                            v[4],
                            light,
                            pose.recoil * 0.06,
                            0.,
                            0.,
                            0.,
                            0.,
                            0.,
                        ]);
                    }
                }
            }
        }
    }

    fn ascension_alignment(slot: usize, ads: f32) -> [f32; 2] {
        let blend = if slot == 2 { 0. } else { ads.clamp(0., 1.) };
        let lowered = [0.105, 0.115, 0.092, 0.120][slot];
        let rear_axis = [0.041, 0.071, 0.0, 0.110][slot];
        [
            -0.065 * (1. - blend),
            lowered * (1. - blend) + rear_axis * blend,
        ]
    }

    fn ascension_offset(
        slot: usize,
        pose: &Pose,
        tick: u64,
        moving: bool,
        height: u16,
        slide_ticks: u8,
        elapsed_since_equip: u64,
    ) -> Point {
        let clips = include_bytes!("../assets/gpu/full-arsenal-motion.aam");
        let reload_duration = [45, 60, 0, 54][slot];
        let (state, progress) = if pose.reload != 0 && reload_duration != 0 {
            (
                7,
                1. - f32::from(pose.reload.min(reload_duration)) / f32::from(reload_duration),
            )
        } else if pose.switching != 0 {
            (9, 1. - f32::from(pose.switching.min(15)) / 15.)
        } else if elapsed_since_equip < 15 {
            (8, elapsed_since_equip as f32 / 15.)
        } else if slot == 2 && pose.guard {
            (11, 0.5)
        } else if slot == 2 && pose.swing > 0. {
            (10, 1. - pose.swing)
        } else if pose.recoil > 0. {
            (6, 1. - pose.recoil.min(1.))
        } else if pose.sliding {
            (3, 1. - f32::from(slide_ticks.min(13)) / 13.)
        } else if pose.ads > 0.5 {
            // Alignment follows the hand/weapon root rather than an extra ADS bob.
            (5, 0.)
        } else if height != 0 {
            (4, (f32::from(height) / 256.).min(0.5))
        } else {
            let state = if pose.sprint > 0.5 {
                2
            } else if moving {
                1
            } else {
                0
            };
            let offset = 4 + (slot * 12 + state) * 16;
            let length = read_u32(clips, offset).max(1);
            (state, (tick % u64::from(length)) as f32 / length as f32)
        };
        let offset = 4 + (slot * 12 + state) * 16 + 4;
        let t = 1. - (progress.clamp(0., 1.) * 2. - 1.).abs();
        let envelope = t * t * (3. - 2. * t);
        std::array::from_fn(|i| read_f32(clips, offset + i * 4) * envelope)
    }

    fn read_u32(data: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(data[offset..offset + 4].try_into().unwrap())
    }

    fn mp5_model() -> Result<&'static [[f32; 9]], &'static str> {
        type Mesh = Result<Vec<[f32; 9]>, &'static str>;
        static MESH: std::sync::OnceLock<Mesh> = std::sync::OnceLock::new();
        MESH.get_or_init(|| {
            let data = include_bytes!("../assets/gpu/mp5-viewmodel.awm");
            let data = data
                .strip_prefix(b"AWM1")
                .ok_or("invalid MP5 mesh header")?;
            let (header, vertices) = data.split_at_checked(4).ok_or("missing MP5 vertex count")?;
            let count = u32::from_le_bytes(header.try_into().unwrap()) as usize;
            if count == 0 || count > 60_000 || count % 3 != 0 || vertices.len() != count * 36 {
                return Err("invalid MP5 mesh size");
            }
            vertices
                .chunks_exact(36)
                .map(|bytes| {
                    let vertex: [f32; 9] = std::array::from_fn(|i| read_f32(bytes, i * 4));
                    if vertex.into_iter().all(f32::is_finite)
                        && vertex[6..].iter().all(|v| (0.0..=1.0).contains(v))
                    {
                        Ok(vertex)
                    } else {
                        Err("invalid MP5 vertex")
                    }
                })
                .collect()
        })
        .as_deref()
        .map_err(|err| *err)
    }

    fn ascension_models() -> Result<&'static [Vec<[f32; 8]>; 4], &'static str> {
        static MODELS: std::sync::OnceLock<Result<[Vec<[f32; 8]>; 4], &'static str>> =
            std::sync::OnceLock::new();
        MODELS
            .get_or_init(|| parse_ascension(include_bytes!("../assets/gpu/full-arsenal.awa")))
            .as_ref()
            .map_err(|error| *error)
    }

    fn parse_ascension(data: &[u8]) -> Result<[Vec<[f32; 8]>; 4], &'static str> {
        let mut data = data
            .strip_prefix(b"AWA1\x04\0\0\0")
            .ok_or("invalid AWA version or slot count")?;
        let mut result = std::array::from_fn(|_| Vec::new());
        for model in &mut result {
            let (header, rest) = data.split_at_checked(4).ok_or("missing AWA mesh length")?;
            let count = u32::from_le_bytes(header.try_into().unwrap()) as usize;
            if count == 0 || count > 60_000 || count % 3 != 0 {
                return Err("invalid AWA triangle count");
            }
            let (payload, next) = rest
                .split_at_checked(count * 32)
                .ok_or("truncated AWA mesh")?;
            model.reserve_exact(count);
            for bytes in payload.chunks_exact(32) {
                let vertex = std::array::from_fn(|i| {
                    f32::from_le_bytes(bytes[i * 4..i * 4 + 4].try_into().unwrap())
                });
                if !vertex.iter().all(|x| x.is_finite())
                    || !(0.0..=1.0).contains(&vertex[3])
                    || !(0.0..=1.0).contains(&vertex[4])
                {
                    return Err("invalid AWA vertex or UV");
                }
                model.push(vertex);
            }
            data = next;
        }
        if !data.is_empty() {
            return Err("unexpected AWA payload");
        }
        Ok(result)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reload_curves_follow_the_authoritative_weapon_timers() {
            let mut rolls = Vec::new();
            for (weapon, duration) in [
                (Weapon::Pistol, 45),
                (Weapon::Shotgun, 60),
                (Weapon::Rifle, 54),
            ] {
                for timer in [0, duration] {
                    let state = reload_pose(weapon, timer);
                    assert_eq!(state.lift, 0.0);
                    assert!(state.prop.is_none());
                }
                let middle = reload_pose(weapon, duration / 2);
                assert!(middle.prop.is_some());
                assert!(!rolls.contains(&middle.roll));
                rolls.push(middle.roll);
            }
            assert!(reload_pose(Weapon::Knife, 20).prop.is_none());
        }

        fn pose(weapon: Weapon) -> Pose {
            Pose {
                weapon,
                swing: 0.0,
                guard: false,
                ads: 0.0,
                sprint: 0.0,
                sliding: false,
                recoil: 0.0,
                shake: 0.0,
                reload: 0,
                switching: 0,
                motion: [0.0; 2],
            }
        }

        #[test]
        fn gpu_pistol_stream_reuses_storage_and_tracks_authoritative_poses() {
            let mut stream = GpuViewmodel::default();
            stream.vertices.reserve_exact(GpuViewmodel::capacity());
            let storage = stream.vertices.capacity();
            let idle = pose(Weapon::Pistol);
            stream.prepare(idle);
            let original = stream.vertices.clone();
            let hand_count = crate::runtime_anatomy::asset().faces.len() * 3;
            assert_eq!(
                original.iter().filter(|v| v[8] == 0.).count(),
                hand_count * 2
            );
            assert!(original.iter().all(|v| v.iter().all(|x| x.is_finite())));
            for changed in [
                Pose { ads: 1., ..idle },
                Pose {
                    motion: [0.1, 0.2],
                    ..idle
                },
                Pose { recoil: 1., ..idle },
                Pose { reload: 22, ..idle },
            ] {
                stream.prepare(changed);
                assert_ne!(stream.vertices, original);
                assert_eq!(stream.vertices.capacity(), storage);
            }
            stream.prepare(Pose { sprint: 1., ..idle });
            assert_eq!(
                stream.vertices.iter().filter(|v| v[8] == 0.).count(),
                hand_count
            );
        }

        #[test]
        fn arsenal_hotfix_calibrates_sights_and_lowering_across_presentations() {
            for (slot, rear, front) in [
                (0, [0.041, 1.345], [0.044, 2.035]),
                (1, [0.071, 1.290], [0.071, 2.680]),
                (3, [0.110, 1.380], [0.110, 2.560]),
            ] {
                let idle = ascension_alignment(slot, 0.);
                let ads = ascension_alignment(slot, 1.);
                assert!(idle[1] > 0.1 && ads[0] == 0.);
                for view in [540., 720.] {
                    let project = |[y, z]: [f32; 2]| (ads[1] - y) * 0.84 * view / z;
                    assert!((project(rear) - project(front)).abs() < 1.);
                }
                let middle = ascension_alignment(slot, 0.5);
                assert!((middle[1] - (idle[1] + ads[1]) * 0.5).abs() < 1e-6);
            }
            assert_eq!(ascension_alignment(2, 0.), ascension_alignment(2, 1.));
        }

        #[test]
        fn mp5_uses_its_original_mesh_and_retains_legacy_rifle_geometry() {
            let pose = pose(Weapon::Rifle);
            let mut stream = GpuViewmodel::default();
            stream
                .prepare_ascension(pose, 1, false, 0, 0, 0., 0., 0.)
                .unwrap();
            let rifle = stream.vertices.clone();
            stream
                .prepare_ascension_with_mp5(pose, 1, false, 0, 0, 0., 0., 0., true)
                .unwrap();
            assert_ne!(stream.vertices, rifle);
            assert_eq!(
                stream.vertices.iter().filter(|v| v[8] == 9.).count(),
                GpuViewmodel::mp5_vertex_count().unwrap()
            );
            stream
                .prepare_ascension(pose, 1, false, 0, 0, 0., 0., 0.)
                .unwrap();
            assert_eq!(stream.vertices, rifle);
        }

        #[test]
        fn ascension_loads_four_distinct_meshes_and_shared_corrected_hands() {
            assert!(parse_ascension(b"AWA1").is_err());
            let mut stream = GpuViewmodel::default();
            let capacity = stream.reserve_for_ascension().unwrap();
            stream.vertices.reserve_exact(capacity);
            let mut counts = std::collections::BTreeSet::new();
            for (slot, weapon) in [
                Weapon::Pistol,
                Weapon::Shotgun,
                Weapon::Knife,
                Weapon::Rifle,
            ]
            .into_iter()
            .enumerate()
            {
                let idle = pose(weapon);
                stream
                    .prepare_ascension(idle, 10, false, 0, 0, 0., 0., 0.)
                    .unwrap();
                assert!(stream.vertices.iter().any(|v| v[8] == 0.));
                assert!(stream.vertices.iter().any(|v| v[8] == 5. + slot as f32));
                assert!(stream
                    .vertices
                    .iter()
                    .all(|v| v.iter().all(|x| x.is_finite())));
                assert!(counts.insert(stream.vertices.len()));
                let baseline = stream.vertices.clone();
                stream
                    .prepare_ascension(
                        Pose {
                            recoil: 0.9,
                            swing: 0.3,
                            ..idle
                        },
                        11,
                        true,
                        0,
                        0,
                        0.75,
                        if slot == 2 { 0. } else { 1. },
                        if slot == 2 { 0. } else { 1. },
                    )
                    .unwrap();
                assert_ne!(stream.vertices, baseline);
                assert!(stream.vertices.iter().any(|v| v[8] >= 5. && v[6] == 0.75));
                assert_eq!(stream.vertices.capacity(), capacity);
                let plume: Vec<_> = stream.vertices.iter().filter(|v| v[8] == 4.).collect();
                assert_eq!(plume.len(), if slot == 2 { 0 } else { 6 });
                assert!(plume.iter().all(|v| v[2] > 1. && v[5] == 1.));
                assert!(!baseline.iter().any(|v| v[8] == 4.));
            }
        }

        #[test]
        fn weapon_models_keep_distinct_silhouettes_and_reuse_depth() {
            let mut depth = Vec::new();
            let mut silhouettes = Vec::new();
            for slot in 0..4 {
                let mut state = pose(Weapon::from_slot(slot).unwrap());
                let mut rgb = vec![0; 320 * 188 * 3];
                draw(&mut rgb, 320, 188, &mut depth, state);
                let silhouette: Vec<_> = rgb.chunks_exact(3).map(|pixel| pixel != [0; 3]).collect();
                assert!(silhouette.iter().any(|&covered| covered));
                assert!(!silhouettes.contains(&silhouette));
                silhouettes.push(silhouette);
                let retained = depth.capacity();
                let original = rgb.clone();
                if slot == 2 {
                    state.guard = true;
                } else {
                    state.reload = 24;
                }
                rgb.fill(0);
                draw(&mut rgb, 320, 188, &mut depth, state);
                assert_ne!(rgb, original);
                assert_eq!(depth.capacity(), retained);
            }
            assert_eq!(Weapon::from_slot(4), None);
        }

        #[test]
        fn all_firearms_show_the_front_sight_at_stable_ads() {
            for weapon in [Weapon::Pistol, Weapon::Shotgun, Weapon::Rifle] {
                let mut state = pose(weapon);
                state.ads = 1.0;
                for (width, height) in [(320, 188), (640, 348), (960, 528)] {
                    let mut rgb = vec![0; width * height * 3];
                    draw(&mut rgb, width, height, &mut Vec::new(), state);
                    let offset = (height / 2 * width + width / 2) * 3;
                    let sight = &rgb[offset..offset + 3];
                    assert!(
                        sight[1] > 150 && sight[0] > sight[2],
                        "{weapon:?} at {width}: {sight:?}"
                    );
                }
            }
        }

        #[test]
        fn ads_sight_axis_stays_centered_at_all_viewport_sizes() {
            let transform = root(&Pose {
                weapon: Weapon::Pistol,
                swing: 0.0,
                guard: false,
                ads: 1.0,
                sprint: 0.0,
                sliding: false,
                recoil: 0.0,
                shake: 0.0,
                reload: 0,
                switching: 0,
                motion: [0.1, 0.2],
            });
            let sight = transform.apply([0.0, 0.0, 2.18]);
            for (width, height, step) in
                [(320, 188, 2), (640, 348, 4), (960, 528, 6), (641, 347, 4)]
            {
                let projection = Projection::new(width, height, step);
                let rear = transform.apply([0.0, 0.0, 1.29]);
                for point in [sight, rear] {
                    let [x, y, _] = projection.project(point);
                    assert_eq!(
                        (x * step as f32, y * step as f32),
                        (width as f32 * 0.5, height as f32 * 0.5)
                    );
                }
            }
        }

        #[test]
        fn front_sight_is_visible_through_the_rear_notch() {
            for (width, height) in [(320, 188), (640, 348), (960, 528)] {
                let mut rgb = vec![0; width * height * 3];
                draw(
                    &mut rgb,
                    width,
                    height,
                    &mut Vec::new(),
                    Pose {
                        weapon: Weapon::Pistol,
                        swing: 0.0,
                        guard: false,
                        ads: 1.0,
                        sprint: 0.0,
                        sliding: false,
                        recoil: 0.0,
                        shake: 0.0,
                        reload: 0,
                        switching: 0,
                        motion: [0.0; 2],
                    },
                );
                let y = height / 2;
                let offset = (y * width + width / 2) * 3;
                let sight = &rgb[offset..offset + 3];
                assert!(sight[1] > 150 && sight[0] > sight[2], "{width}: {sight:?}");
            }
        }

        #[test]
        fn near_plane_keeps_the_visible_part_of_a_triangle() {
            let back = [0.0, 0.0, -NEAR];
            let right = [2.0, 0.0, NEAR * 3.0];
            let bottom = [0.0, 2.0, NEAR * 3.0];
            let (polygon, count) = clip_near([back, right, bottom]);
            assert_eq!(count, 4);
            assert_eq!(polygon, [[0.0, 1.0, NEAR], [1.0, 0.0, NEAR], right, bottom]);
            assert_eq!(clip_near([back; 3]).1, 0);
            assert_eq!(clip_near([right, bottom, [1.0, 1.0, NEAR]]).1, 3);
        }

        #[test]
        fn near_triangle_occludes_far_triangle() {
            let mut depth = [0.0; 16];
            let mut color = [[0; 3]; 16];
            let mut raster = Raster {
                size: (4, 4),
                depth: &mut depth,
                projection: Projection::new(4, 4, 1),
                pixel: |x: usize, y: usize, value| color[y * 4 + x] = value,
            };
            raster.triangle(
                [[0.0, 0.0, 0.8], [4.0, 0.0, 0.8], [0.0, 4.0, 0.8]],
                [100, 0, 0],
                Grain::Metal,
            );
            raster.triangle(
                [[0.0, 0.0, 0.3], [4.0, 0.0, 0.3], [0.0, 4.0, 0.3]],
                [0, 100, 0],
                Grain::Metal,
            );
            assert!(color[5][0] > 0 && color[5][1] == 0);
        }
    }
}
