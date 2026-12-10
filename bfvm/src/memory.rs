use crate::{diagnostics::Error, ir::Motion};

#[derive(Debug)]
pub struct Tape {
    bytes: Vec<u8>,
    pointer: usize,
}

impl Tape {
    pub fn zeroed(size: usize) -> Result<Self, Error> {
        if size == 0 {
            return Err(Error::EmptyTape);
        }
        let mut bytes = Vec::new();
        bytes
            .try_reserve_exact(size)
            .map_err(|_| Error::Allocation)?;
        bytes.resize(size, 0);
        Ok(Self { bytes, pointer: 0 })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn pointer(&self) -> usize {
        self.pointer
    }
    pub fn current(&self) -> u8 {
        self.bytes[self.pointer]
    }
    pub(crate) fn write(&mut self, byte: u8) {
        self.bytes[self.pointer] = byte;
    }

    pub(crate) fn add(&mut self, delta: u8) {
        self.write(self.current().wrapping_add(delta));
    }

    pub(crate) fn span(&self, motion: Motion) -> Option<(usize, usize)> {
        let low = self.pointer.checked_add_signed(motion.low)?;
        let high = self.pointer.checked_add_signed(motion.high)?;
        (high < self.bytes.len()).then_some((low, high))
    }

    pub(crate) fn shift(&mut self, by: isize) {
        self.pointer = self.pointer.wrapping_add_signed(by);
    }

    pub(crate) fn edit(&mut self, offset: isize, delta: u8) {
        let cell = &mut self.bytes[self.pointer.wrapping_add_signed(offset)];
        *cell = cell.wrapping_add(delta);
    }

    pub(crate) fn replay(&mut self, source: &[u8], start: usize) -> Result<(), Error> {
        for (index, &op) in source.iter().enumerate() {
            match op {
                b'+' => self.add(1),
                b'-' => self.add(255),
                b'>' | b'<' => {
                    let step = if op == b'>' { 1 } else { -1 };
                    let next = self
                        .pointer
                        .checked_add_signed(step)
                        .filter(|&address| address < self.bytes.len());
                    self.pointer = next.ok_or(Error::Bounds {
                        offset: start + index,
                        pointer: self.pointer,
                    })?;
                }
                _ => unreachable!("fault replay receives a straight-line block"),
            }
        }
        Ok(())
    }
}
