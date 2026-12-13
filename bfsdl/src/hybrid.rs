//! BFG v1 decoder and rasterizer. Projected cell coverage comes from Brainfuck.

pub const VERSION: u8 = 1;
const HEADER: usize = 20;
const MATERIALS: &[u8] = b" .~WVBNDSLTCAKGHXpgmdo";

#[derive(Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub width: usize,
    pub height: usize,
    pub map_width: usize,
    pub map_height: usize,
    pub hud: &'a [u8],
    cells: &'a [u8],
    map: &'a [u8],
}

pub fn decode(bytes: &[u8]) -> Result<Frame<'_>, &'static str> {
    if bytes.len() < HEADER || bytes[..4] != [b'B', b'F', b'G', VERSION] {
        return Err("invalid BFG header or version");
    }
    let [width, height, map_width, map_height] =
        [bytes[4], bytes[5], bytes[6], bytes[7]].map(usize::from);
    if !(1..=64).contains(&width)
        || !(1..=48).contains(&height)
        || !(4..=48).contains(&map_width)
        || !(4..=48).contains(&map_height)
    {
        return Err("invalid BFG dimensions");
    }
    let cell_end = HEADER + width * height * 2;
    let end = cell_end + (map_width + 1) * map_height;
    if bytes.len() != end + 1 || bytes[end] != 0x1e {
        return Err("incomplete or oversized BFG frame");
    }
    let hud = &bytes[8..HEADER];
    if hud[0] > 5
        || hud[1] > 2
        || hud[2..5].iter().any(|value| *value > 1)
        || hud[6] > 16
        || hud[9] > 6
        || hud[10] > 99
        || hud[11] > 5
    {
        return Err("invalid BFG HUD fields");
    }
    let cells = &bytes[HEADER..cell_end];
    let map = &bytes[cell_end..end];
    if cells
        .chunks_exact(2)
        .any(|cell| !MATERIALS.contains(&cell[0]) || cell[1] > 8)
    {
        return Err("unknown BFG material or light");
    }
    if map.chunks_exact(map_width + 1).any(|row| {
        row[map_width] != b'\n'
            || row[..map_width]
                .iter()
                .any(|b| !b"#.DXACGHKESTZestz^>v<".contains(b))
    }) {
        return Err("invalid BFG minimap");
    }
    Ok(Frame {
        width,
        height,
        map_width,
        map_height,
        hud,
        cells,
        map,
    })
}

pub fn fit(
    (width, height): (usize, usize),
    (out_w, out_h): (u32, u32),
) -> Option<(f32, f32, f32, f32)> {
    if out_w == 0 || out_h == 0 || width == 0 || height == 0 {
        return None;
    }
    let scale = (out_w as f32 / width as f32).min(out_h as f32 / height as f32);
    let (w, h) = (width as f32 * scale, height as f32 * scale);
    Some(((out_w as f32 - w) * 0.5, (out_h as f32 - h) * 0.5, w, h))
}

#[derive(Clone, Copy)]
pub struct Options {
    pub minimap: bool,
    pub effects: bool,
    pub monochrome: bool,
}

pub fn compose(
    frame: &Frame<'_>,
    (width, height): (usize, usize),
    options: Options,
    rgb: &mut Vec<u8>,
    font: impl Fn(char) -> Option<[u8; 8]>,
) {
    let view = height - 12;
    rgb.resize(width * height * 3, 0);
    for y in 0..view {
        for x in 0..width {
            let index = 2 * (y * frame.height / view * frame.width + x * frame.width / width);
            let color = crate::materials::pixel(
                frame.cells[index],
                frame.cells[index + 1],
                x,
                y,
                options.effects,
            );
            put(rgb, width, x, y, color);
        }
    }
    overlay(frame, (width, height), options, rgb, font, true);
}

pub(crate) fn overlay_frame<'a>(
    hud: &'a [u8],
    (map_width, map_height): (usize, usize),
    map: &'a [u8],
) -> Frame<'a> {
    Frame {
        width: 0,
        height: 0,
        map_width,
        map_height,
        hud,
        cells: &[],
        map,
    }
}

pub(crate) fn overlay(
    frame: &Frame<'_>,
    (width, height): (usize, usize),
    options: Options,
    rgb: &mut [u8],
    font: impl Fn(char) -> Option<[u8; 8]>,
    classic_reticle: bool,
) {
    let view = height - 12;
    rgb[view * width * 3..].fill(15);
    let h = frame.hud;
    let weapon = ["P", "SG", "M", "AR"][usize::from(h[1])];
    let ammo = if h[1] == 2 {
        "--".to_owned()
    } else {
        format!("{}/{}", h[9], h[10])
    };
    let state = if h[4] != 0 {
        " PAUSE"
    } else if h[3] != 0 {
        " GUARD"
    } else if h[5] != 0 {
        " LOAD"
    } else {
        ""
    };
    let key = if h[2] != 0 { " K" } else { "" };
    let line = format!("HP{} {weapon} {ammo}{key}{state}", h[0]);
    let hint = [
        "",
        "DOOR LOCKED",
        "NO SHOTGUN",
        "EMPTY MAG",
        "NO RESERVE",
        "RELOADING",
    ][usize::from(h[11])];
    for (index, ch) in hint.chars().enumerate() {
        if let Some(glyph) = font(ch) {
            for (y, bits) in glyph.into_iter().enumerate() {
                for x in 0..8 {
                    if bits & (1 << x) != 0 {
                        put(rgb, width, 3 + index * 8 + x, view - 10 + y, [235, 193, 96]);
                    }
                }
            }
        }
    }
    for (index, ch) in line.chars().take((width - 6) / 7).enumerate() {
        if let Some(glyph) = font(ch) {
            for (y, bits) in glyph.into_iter().enumerate() {
                for x in 0..8 {
                    if bits & (1 << x) != 0 {
                        put(rgb, width, 3 + index * 7 + x, view + 2 + y, [216, 240, 239]);
                    }
                }
            }
        }
    }
    if classic_reticle {
        let (cx, cy) = (width / 2, view / 2);
        for (x, y) in [(cx - 2, cy), (cx + 2, cy), (cx, cy - 2), (cx, cy + 2)] {
            put(rgb, width, x, y, [215, 238, 239]);
        }
    }
    if options.minimap {
        // A fixed screen-space rectangle. Larger maps are sampled more densely.
        const SIZE: usize = 32;
        let origin = width - SIZE - 4;
        let mut player = None;
        for (index, mark) in frame.map.iter().enumerate() {
            if b"^>v<".contains(mark) {
                player = Some((
                    index % (frame.map_width + 1),
                    index / (frame.map_width + 1),
                    *mark,
                ));
            }
        }
        for y in 0..SIZE {
            for x in 0..SIZE {
                let mark = frame.map[(y * frame.map_height / SIZE) * (frame.map_width + 1)
                    + x * frame.map_width / SIZE];
                let color = match mark {
                    b'#' => [78, 96, 105],
                    b'D' | b'K' => [204, 151, 54],
                    b'X' => [60, 195, 168],
                    b'.' => [12, 23, 28],
                    _ => [162, 77, 80],
                };
                put(rgb, width, origin + x, 4 + y, color);
            }
        }
        if let Some((x, y, facing)) = player {
            let x = origin + x * SIZE / frame.map_width;
            let y = 4 + y * SIZE / frame.map_height;
            let (dx, dy) = match facing {
                b'^' => (0, -1),
                b'>' => (1, 0),
                b'v' => (0, 1),
                _ => (-1, 0),
            };
            put(rgb, width, x, y, [238, 248, 248]);
            put(
                rgb,
                width,
                (x as isize + dx) as usize,
                (y as isize + dy) as usize,
                [72, 242, 213],
            );
        }
    }
    if options.monochrome {
        for color in rgb.chunks_exact_mut(3) {
            let gray =
                ((u16::from(color[0]) + 2 * u16::from(color[1]) + u16::from(color[2])) / 4) as u8;
            color.fill(gray);
        }
    }
}

pub(crate) fn put(rgb: &mut [u8], width: usize, x: usize, y: usize, color: [u8; 3]) {
    let at = 3 * (y * width + x);
    rgb[at..at + 3].copy_from_slice(&color);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<u8> {
        let mut input = b"BFG\x01\x02\x02\x04\x04".to_vec();
        input.extend([5, 0, 0, 0, 0, 0, 8, 1, 0, 6, 12, 0]);
        input.extend([b'W', 2, b'D', 4, b'p', 8, b'.', 1]);
        input.extend(b"####\n#>.#\n#.X#\n####\n\x1e");
        input
    }

    #[test]
    fn validates_header_length_and_resources() {
        let mut input = sample();
        assert_eq!(decode(&input).unwrap().map_width, 4);
        assert!(decode(&input[..input.len() - 1]).is_err());
        input[HEADER] = 255;
        assert!(decode(&input).is_err());
        input[HEADER] = b'W';
        input[3] = 2;
        assert!(decode(&input).is_err());
    }

    #[test]
    fn rasterizes_and_fits_two_viewports() {
        let input = sample();
        let frame = decode(&input).unwrap();
        for size in [(160, 100), (240, 150)] {
            let mut rgb = Vec::new();
            compose(
                &frame,
                size,
                Options {
                    minimap: true,
                    effects: false,
                    monochrome: false,
                },
                &mut rgb,
                |_| None,
            );
            assert_eq!(rgb.len(), size.0 * size.1 * 3);
            assert_ne!(rgb[..3], rgb[size.0 * 3 - 3..size.0 * 3]);
        }
        assert_eq!(fit((160, 100), (800, 600)), Some((0., 50., 800., 500.)));
        assert_eq!(fit((160, 100), (600, 800)), Some((0., 212.5, 600., 375.)));
        assert_eq!(fit((160, 100), (0, 800)), None);
    }
}
