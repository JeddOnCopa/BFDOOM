//! Interpret the framebuffer transport used by the terminal.

pub const END: u8 = 0x1e;
pub const HOME: u8 = 0x0c;
pub const DEFAULT: usize = 7;

#[derive(Debug, PartialEq)]
pub struct FrameFit {
    pub scale: f32,
    pub left: f32,
    pub top: f32,
}

pub fn fit(rows: &[Vec<Cell>], output: (u32, u32)) -> Option<FrameFit> {
    let (w, h) = output;
    if w == 0 || h == 0 {
        return None;
    }
    let width = rows.iter().map(Vec::len).max().unwrap_or(0).max(1) as f32 * 8.0;
    let height = rows.len().max(1) as f32 * 9.0;
    let scale = (w as f32 / width).min(h as f32 / height);
    Some(FrameFit {
        left: (w as f32 - width * scale) / 2.0,
        top: (h as f32 - height * scale) / 2.0,
        scale,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub byte: u8,
    pub ink: usize,
}

pub fn decode(bytes: &[u8]) -> Vec<Vec<Cell>> {
    let mut rows = vec![Vec::new()];
    let mut ink = DEFAULT;
    let mut cursor = 0;
    while let Some(&byte) = bytes.get(cursor) {
        cursor += 1;
        match byte {
            b'\n' => rows.push(Vec::new()),
            b'\r' | HOME | END => {}
            0x1b if bytes.get(cursor) == Some(&b'[') => {
                cursor += 1;
                let start = cursor;
                while bytes
                    .get(cursor)
                    .is_some_and(|b| !(0x40..=0x7e).contains(b))
                {
                    cursor += 1;
                }
                if bytes.get(cursor) == Some(&b'm') {
                    for part in bytes[start..cursor].split(|b| *b == b';') {
                        let value = if part.is_empty() {
                            Some(0)
                        } else {
                            std::str::from_utf8(part)
                                .ok()
                                .and_then(|p| p.parse::<u8>().ok())
                        };
                        match value {
                            Some(0 | 39) => ink = DEFAULT,
                            Some(n @ 30..=37) => ink = usize::from(n - 30),
                            Some(n @ 90..=97) => ink = usize::from(n - 90 + 8),
                            _ => {}
                        }
                    }
                }
                cursor += usize::from(cursor < bytes.len());
            }
            0x20..=0x7e => rows.last_mut().unwrap().push(Cell { byte, ink }),
            _ => {}
        }
    }
    if rows.last().is_some_and(Vec::is_empty) && rows.len() > 1 {
        rows.pop();
    }
    rows
}

pub fn terminal_order(bytes: &[u8]) -> Vec<u8> {
    if let Some(start) = bytes.iter().rposition(|byte| *byte == HOME) {
        [&bytes[start + 1..], &bytes[..start]].concat()
    } else {
        bytes.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fit_uses_the_available_area_without_distorting_glyphs() {
        let rows = decode(b"0123456789\n0123456789");
        let wide = fit(&rows, (201, 100)).unwrap();
        assert!((wide.scale * 80.0 - 201.0).abs() < 0.001);
        assert!(wide.left.abs() < 0.001 && wide.top > 0.0);
        let tall = fit(&rows, (100, 18)).unwrap();
        assert_eq!(
            tall,
            FrameFit {
                scale: 1.0,
                left: 10.0,
                top: 0.0
            }
        );
        assert!(fit(&rows, (100, 0)).is_none());
    }

    #[test]
    fn terminal_frame_order_spaces_and_sgr_are_preserved() {
        let rows = decode(&terminal_order(
            b"Notice\n\x0c\x1b[36mA \x1b[0mB\r\n\x1b[31mC\x1b[39m\n",
        ));
        assert_eq!(
            rows.iter()
                .map(|row| row.iter().map(|cell| cell.byte).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
            [b"A B".to_vec(), b"C".to_vec(), b"Notice".to_vec()]
        );
        assert_eq!(
            rows[0].iter().map(|cell| cell.ink).collect::<Vec<_>>(),
            [6, 6, DEFAULT]
        );
        assert_eq!(rows[1][0].ink, 1);
        assert_eq!(rows[2][0].ink, DEFAULT);
    }
}
