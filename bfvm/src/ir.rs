#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub end: isize,
    pub low: isize,
    pub high: isize,
}

#[derive(Clone, Copy, Debug)]
pub struct Edit {
    pub offset: isize,
    pub delta: u8,
}

#[derive(Debug)]
pub enum Op {
    Input,
    Output,
    JumpZero(usize),
    JumpNonzero(usize),
    Add(u8),
    Shift(Motion),
    Block {
        motion: Motion,
        edits: Box<[Edit]>,
    },
    Clear {
        inverse: u8,
    },
    Linear {
        motion: Motion,
        inverse: u8,
        edits: Box<[Edit]>,
    },
    Scan(Motion),
}

#[derive(Debug)]
pub struct Instruction {
    pub op: Op,
    pub start: usize,
    pub len: usize,
    pub pointer_count: u64,
}

#[derive(Debug)]
pub struct Program {
    pub(crate) source: Vec<u8>,
    pub(crate) code: Vec<Instruction>,
}

impl Program {
    /// Owned storage retained after compilation, excluding allocator metadata.
    pub fn retained_bytes(&self) -> usize {
        self.source.capacity()
            + self.code.capacity() * std::mem::size_of::<Instruction>()
            + self
                .code
                .iter()
                .map(|item| match &item.op {
                    Op::Block { edits, .. } | Op::Linear { edits, .. } => {
                        edits.len() * std::mem::size_of::<Edit>()
                    }
                    _ => 0,
                })
                .sum::<usize>()
    }

    pub fn source_len(&self) -> usize {
        self.source.len()
    }
    pub fn operation_count(&self) -> usize {
        self.code.len()
    }
}
