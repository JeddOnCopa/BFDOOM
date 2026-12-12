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
