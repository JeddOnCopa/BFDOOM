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

pub struct PistolPose {
    pub one_arm: bool,
    pub reload_ticks: u8,
    pub flash: f64,
    pub tick: u16,
}

pub fn pistol(pose: PistolPose, pixel: &mut impl FnMut(i32, i32, [u8; 3])) {
    let light = (pose.flash * 42.0) as u8;
    draw(&SLEEVE, (0, 1), true, light / 2, pixel);
    if !pose.one_arm {
        let offset = if pose.reload_ticks == 0 {
            (0, 0)
        } else {
            (-4, 4)
        };
        draw(&SLEEVE, offset, false, light / 2, pixel);
        draw(&GLOVE, offset, false, light / 2, pixel);
    }
    draw(&GLOVE, (3, 0), true, light / 2, pixel);
    let slide = if pose.flash > 0.55 { 3 } else { 0 };
    draw(&PISTOL, (0, slide), false, light, pixel);

    if (7..=36).contains(&pose.reload_ticks) {
        let elapsed = i32::from(36 - pose.reload_ticks);
        let offset = (
            12 - elapsed / 4,
            -20 + elapsed.min(14) / 3 - (elapsed - 14).max(0) / 2,
        );
        draw(&MAGAZINE, offset, false, 0, pixel);
        if pose.reload_ticks < 23 {
            draw(&ROUND, (offset.0 + 1, offset.1 - 4), false, 0, pixel);
        }
    }
    if pose.flash > 0.4 {
        let flare = i32::from(pose.tick % 3) - 1;
        for dy in -5_i32..=5 {
            for dx in -5_i32..=5 {
                if dx.abs() + dy.abs() <= 6 && (dx.abs() <= 1 || dy.abs() <= 1) {
                    pixel(
                        dx + flare,
                        -40 + dy + slide,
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

    fn pixels(reload_ticks: u8, flash: f64, one_arm: bool) -> Vec<(i32, i32, [u8; 3])> {
        let mut pixels = Vec::new();
        pistol(
            PistolPose {
                one_arm,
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
        let idle = pixels(0, 0.0, false);
        let sprint = pixels(0, 0.0, true);
        let reload = pixels(20, 0.0, false);
        let firing = pixels(0, 0.8, false);
        assert!(sprint.len() < idle.len());
        assert!(reload.iter().any(|(_, _, rgb)| *rgb == [194, 153, 79]));
        assert!(!idle.iter().any(|(_, _, rgb)| *rgb == [255, 247, 192]));
        assert!(firing.iter().any(|(_, _, rgb)| *rgb == [255, 247, 192]));
        assert_eq!(idle, pixels(0, 0.0, false));
    }
}
