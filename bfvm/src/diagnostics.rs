use std::{fmt, io};

#[derive(Debug)]
pub enum Error {
    Unmatched { opcode: u8, offset: usize },
    Bounds { offset: usize, pointer: usize },
    EmptyTape,
    Allocation,
    Io(io::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unmatched { opcode, offset } => {
                write!(f, "unmatched {} at instruction {offset}", *opcode as char)
            }
            Self::Bounds { offset, pointer } => {
                write!(f, "tape bounds at instruction {offset}, pointer {pointer}")
            }
            Self::EmptyTape => f.write_str("tape must contain at least one cell"),
            Self::Allocation => f.write_str("unable to allocate tape"),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<io::Error> for Error {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
