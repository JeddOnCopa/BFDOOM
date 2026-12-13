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
    struct BoxPart {
        center: Point,
        half: Point,
        color: [u8; 3],
        taper: f32,
    }

    const fn part(center: Point, half: Point, color: [u8; 3]) -> BoxPart {
        BoxPart {
            center,
            half,
            color,
            taper: 1.0,
        }
    }

    const fn tapered(center: Point, half: Point, color: [u8; 3], taper: f32) -> BoxPart {
        BoxPart {
            taper,
            ..part(center, half, color)
        }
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

    const SHOTGUN: [BoxPart; 10] = {
        let [front, left, right, base] = sight(2.91);
        [
            tapered([0.0, 0.145, 1.63], [0.151, 0.085, 0.46], DARK_STEEL, 0.82),
            part([0.0, 0.077, 2.44], [0.048, 0.047, 0.71], [86, 103, 109]),
            part([0.0, 0.181, 2.36], [0.040, 0.036, 0.60], DARK_STEEL),
            tapered([0.0, 0.197, 2.12], [0.133, 0.065, 0.30], WOOD, 0.86),
            tapered([0.0, 0.225, 1.13], [0.113, 0.131, 0.27], WOOD, 0.66),
            part([0.0, 0.052, 2.91], [0.034, 0.023, 0.07], DARK_STEEL),
            front,
            left,
            right,
            base,
        ]
    };
    const RIFLE: [BoxPart; 12] = {
        let [front, left, right, base] = sight(2.89);
        [
            tapered([0.0, 0.148, 1.70], [0.139, 0.091, 0.43], DARK_STEEL, 0.93),
            part([0.0, 0.078, 1.76], [0.103, 0.032, 0.44], [85, 99, 104]),
            tapered([0.0, 0.11, 2.42], [0.116, 0.070, 0.36], POLYMER, 0.75),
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
            front,
            left,
            right,
            base,
        ]
    };
    const KNIFE: [BoxPart; 4] = [
        tapered([0.0, 0.262, 1.37], [0.052, 0.047, 0.25], POLYMER, 0.80),
        part([0.0, 0.255, 1.65], [0.095, 0.024, 0.041], DARK_STEEL),
        tapered([0.0, 0.249, 1.96], [0.074, 0.015, 0.31], BRIGHT_STEEL, 0.65),
        tapered([0.0, 0.249, 2.40], [0.048, 0.010, 0.13], BRIGHT_STEEL, 0.04),
    ];

    const PISTOL: [BoxPart; 10] = [
        part([0.0, 0.125, 1.69], [0.125, 0.074, 0.52], [75, 89, 95]),
        part([0.0, 0.063, 1.78], [0.112, 0.045, 0.54], [108, 128, 136]),
        part([0.0, 0.092, 2.33], [0.09, 0.058, 0.025], [64, 76, 83]),
        tapered([0.0, 0.252, 1.29], [0.098, 0.145, 0.131], WOOD, 0.82),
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
        part([0.080, 0.298, 1.23], [0.111, 0.093, 0.17], [56, 60, 65]),
        part([0.20, 0.449, 0.97], [0.138, 0.134, 0.22], [34, 79, 75]),
        part([-0.100, 0.300, 1.48], [0.101, 0.092, 0.19], [46, 53, 59]),
        part([-0.26, 0.467, 1.09], [0.128, 0.138, 0.29], [29, 62, 66]),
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
        yaw: f32,
        roll: f32,
    }

    impl Transform {
        fn apply(self, [x, y, z]: Point) -> Point {
            let (ys, yc) = self.yaw.sin_cos();
            let (rs, rc) = self.roll.sin_cos();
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
        ReloadPose {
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
        Transform {
            shift: [
                hip * (0.36 + 0.19 * pose.sprint + pose.motion[0]) + pose.shake
                    - attack * 0.42
                    - guard * 0.17,
                hip * (0.16 + pose.motion[1]) + reload.lift + 0.27 * switching
                    - pose.recoil * 0.04
                    - attack * 0.24
                    - guard * 0.16,
                -pose.recoil * 0.07 + attack * 0.12,
            ],
            yaw: hip * (-0.18 - 0.19 * pose.sprint) - attack * 0.53 - guard * 0.25,
            roll: if pose.sliding {
                0.35
            } else {
                -0.42 * pose.sprint
            } + reload.roll
                + attack * 0.40
                - guard * 0.33,
        }
    }

    const FACES: [[usize; 4]; 6] = [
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
        fn triangle(&mut self, [a, b, c]: [Point; 3], color: [u8; 3]) {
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
                        let texel = ((w[1] * 8.0) as u8 ^ (w[2] * 8.0) as u8) & 1;
                        (self.pixel)(x, y, color.map(|channel| channel.saturating_sub(texel * 5)));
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
                        self.triangle(indices.map(|index| projected[index]), tint);
                    } else {
                        let (polygon, count) = clip_near(indices.map(|index| vertices[index]));
                        for i in 2..count {
                            self.triangle(
                                [polygon[0], polygon[i - 1], polygon[i]]
                                    .map(|point| self.projection.project(point)),
                                tint,
                            );
                        }
                    }
                }
            }
        }
    }

    pub fn draw(
        rgb: &mut [u8],
        width: usize,
        view_height: usize,
        depth: &mut Vec<f32>,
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
                        *center = position + offset;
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
                raster.mesh(cuff, transform, light * 0.45);
            }
        }
        for (index, mut gun) in model.mesh.iter().copied().enumerate() {
            if pose.weapon == Weapon::Rifle && index == 5 && reload.prop.is_some() {
                continue;
            }
            if index == model.cycle {
                gun.center[2] -= pose.recoil * 0.10;
            }
            raster.mesh(gun, transform, light);
        }
        if let Some(prop) = reload.prop {
            raster.mesh(prop, transform, 0.0);
        }
        if let Some(z) = model.muzzle.filter(|_| pose.recoil > 0.50) {
            let spread = if pose.weapon == Weapon::Shotgun {
                0.22
            } else {
                0.15
            };
            let flash = tapered([0.0, 0.085, z], [spread, 0.105, 0.085], [253, 165, 56], 0.2);
            raster.mesh(flash, transform, 45.0);
        }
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
            );
            raster.triangle(
                [[0.0, 0.0, 0.3], [4.0, 0.0, 0.3], [0.0, 4.0, 0.3]],
                [0, 100, 0],
            );
            assert!(color[5][0] > 0 && color[5][1] == 0);
        }
    }
}
