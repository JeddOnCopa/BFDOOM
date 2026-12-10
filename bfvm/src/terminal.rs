use std::io::{self, Write};

pub struct Terminal<W> {
    writer: W,
    redraw: bool,
}

impl<W: Write> Terminal<W> {
    pub fn new(writer: W, redraw: bool) -> Self {
        Self { writer, redraw }
    }
}

impl<W: Write> Write for Terminal<W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if !self.redraw {
            return self.writer.write(bytes);
        }
        for &byte in bytes {
            if byte == 12 {
                self.writer.write_all(b"\x1b[H\x1b[2J")?;
            } else if cfg!(windows) && byte == b'\n' {
                self.writer.write_all(b"\r\n")?;
            } else {
                self.writer.write_all(&[byte])?;
            }
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}
