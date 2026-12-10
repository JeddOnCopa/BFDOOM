//! Interpret the framebuffer transport used by the terminal.

pub const END: u8 = 0x1e;
pub const HOME: u8 = 0x0c;
pub const DEFAULT: usize = 7;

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
