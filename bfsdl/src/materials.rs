//! Original 16 × 16 procedural screen-space texture swatches.

pub fn pixel(material: u8, light: u8, x: usize, y: usize, effects: bool) -> [u8; 3] {
    let (u, v) = (x & 15, y & 15);
    let seam = u == 0 || v == 0;
    let grain = ((u * 19 + v * 13 + u * v) % 11) as u8;
    let (base, shade) = match material {
        b'W' => ([83, 96, 104], if seam { 46 } else { 91 + grain }),
        b'V' => (
            [65, 124, 132],
            if seam {
                48
            } else if v == 3 {
                125
            } else {
                92 + grain
            },
        ),
        b'B' => (
            [109, 79, 91],
            if effects && (u + 2 * v) % 13 == 0 {
                135
            } else {
                88 + grain
            },
        ),
        b'N' => (
            [62, 88, 109],
            if u == 2 && v % 4 == 0 {
                145
            } else {
                90 + grain
            },
        ),
        b'D' => (
            [142, 108, 52],
            if u % 8 == 0 || v == 0 { 59 } else { 94 + grain },
        ),
        b'd' => ([98, 83, 62], if seam { 56 } else { 94 + grain }),
        b'o' => ([46, 153, 143], if seam { 65 } else { 104 }),
        b'X' => ([38, 149, 123], if seam { 65 } else { 103 }),
        b'.' => ([42, 48, 56], if seam { 65 } else { 95 + grain }),
        b'~' => ([30, 55, 66], if v == 4 { 129 } else { 94 }),
        b' ' => ([20, 27, 37], 98 + grain),
        b'S' | b'L' | b'T' => (
            [148, 45, 68],
            if (u + v) % 7 < 2 { 137 } else { 97 + grain },
        ),
        b'C' => (
            [173, 48, 96],
            if u == 4 || u == 11 { 135 } else { 96 + grain },
        ),
        b'p' | b'g' | b'm' => {
            let base = match material {
                b'p' => [118, 143, 148],
                b'g' => [111, 139, 130],
                _ => [96, 172, 177],
            };
            (
                base,
                if light == 4 && effects {
                    146
                } else {
                    90 + grain
                },
            )
        }
        b'K' | b'A' => ([185, 148, 54], 92 + grain),
        b'G' | b'H' => ([56, 176, 146], 90 + grain),
        _ => ([32, 38, 47], 100),
    };
    let level = match light {
        0 => 72,
        1 => 65,
        2 => 98,
        4 => 114,
        5 => 91,
        _ => 100,
    };
    base.map(|v| (v as u32 * shade as u32 * level / 10_000).min(255) as u8)
}
