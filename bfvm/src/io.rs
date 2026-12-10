use std::io::{self, BufRead, Write};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Input {
    Byte(u8),
    Eof,
    Pending,
}

pub trait Device {
    fn input(&mut self) -> io::Result<Input>;
    fn output(&mut self, byte: u8) -> io::Result<()>;
}

pub struct Stream<R, W> {
    pub input: R,
    pub output: W,
}

impl<R: BufRead, W: Write> Device for Stream<R, W> {
    fn input(&mut self) -> io::Result<Input> {
        self.output.flush()?;
        match self.input.fill_buf()?.first().copied() {
            Some(byte) => {
                self.input.consume(1);
                Ok(Input::Byte(byte))
            }
            None => Ok(Input::Eof),
        }
    }

    fn output(&mut self, byte: u8) -> io::Result<()> {
        self.output.write_all(&[byte])
    }
}
