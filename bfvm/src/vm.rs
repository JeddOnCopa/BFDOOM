use crate::{
    diagnostics::Error,
    io::{Device, Input},
    ir::{Op, Program},
    memory::Tape,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Stop {
    Finished,
    WaitingForInput,
    QuantumExpired,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub dispatches: u64,
    pub source_steps: u64,
    pub pointer_steps: u64,
    pub highest_cell: usize,
}

pub trait Observer {
    type Stamp;
    fn begin(&mut self, offset: usize) -> Self::Stamp;
    fn end(
        &mut self,
        stamp: Self::Stamp,
        source_steps: u64,
        pointer_steps: u64,
        low: usize,
        high: usize,
    );
}

impl Observer for () {
    type Stamp = ();
    fn begin(&mut self, _: usize) {}
    fn end(&mut self, _: (), _: u64, _: u64, _: usize, _: usize) {}
}

pub struct Vm {
    pub tape: Tape,
    pub stats: Stats,
    pc: usize,
}

impl Vm {
    pub fn new(cells: usize) -> Result<Self, Error> {
        Ok(Self {
            tape: Tape::zeroed(cells)?,
            stats: Stats::default(),
            pc: 0,
        })
    }

    pub fn run(&mut self, program: &Program, device: &mut impl Device) -> Result<Stop, Error> {
        self.resume(program, device, u64::MAX, &mut ())
    }

    /// A pending input leaves both the instruction pointer and tape intact.
    /// A quantum counts IR dispatches. Use the same program across resumes.
    pub fn resume(
        &mut self,
        program: &Program,
        device: &mut impl Device,
        quantum: u64,
        observer: &mut impl Observer,
    ) -> Result<Stop, Error> {
        let mut remaining = quantum;
        while let Some(instruction) = program.code.get(self.pc) {
            if remaining == 0 {
                return Ok(Stop::QuantumExpired);
            }
            let stamp = observer.begin(instruction.start);
            let mut next = self.pc + 1;
            let mut source_steps = instruction.len as u64;
            let mut low = self.tape.pointer();
            let mut high = low;
            let start = instruction.start;
            let end = start + instruction.len;
            match &instruction.op {
                Op::Input => match device.input()? {
                    Input::Pending => return Ok(Stop::WaitingForInput),
                    Input::Eof => self.tape.write(0),
                    Input::Byte(byte) => self.tape.write(byte),
                },
                Op::Output => device.output(self.tape.current())?,
                Op::JumpZero(target) => {
                    if self.tape.current() == 0 {
                        next = *target;
                    }
                }
                Op::JumpNonzero(target) => {
                    if self.tape.current() != 0 {
                        next = *target;
                    }
                }
                Op::Add(delta) => self.tape.add(*delta),
                Op::Shift(motion) => {
                    if let Some(span) = self.tape.span(*motion) {
                        (low, high) = span;
                        self.tape.shift(motion.end);
                    } else {
                        self.tape.replay(&program.source[start..end], start)?;
                    }
                }
                Op::Block { motion, edits } => {
                    if let Some(span) = self.tape.span(*motion) {
                        (low, high) = span;
                        for edit in edits {
                            self.tape.edit(edit.offset, edit.delta);
                        }
                        self.tape.shift(motion.end);
                    } else {
                        self.tape.replay(&program.source[start..end], start)?;
                    }
                }
                Op::Clear { inverse } => {
                    let iterations = self.tape.current().wrapping_mul(*inverse);
                    source_steps = 1 + u64::from(iterations) * (source_steps - 1);
                    self.tape.write(0);
                }
                Op::Linear {
                    motion,
                    inverse,
                    edits,
                } => {
                    let iterations = self.tape.current().wrapping_mul(*inverse);
                    source_steps = 1 + u64::from(iterations) * (source_steps - 1);
                    if iterations != 0 {
                        if let Some(span) = self.tape.span(*motion) {
                            (low, high) = span;
                            for edit in edits {
                                self.tape
                                    .edit(edit.offset, edit.delta.wrapping_mul(iterations));
                            }
                            self.tape.write(0);
                        } else {
                            // Replay this iteration to preserve the precise fault and
                            // any state changes before the offending pointer move.
                            self.tape
                                .replay(&program.source[start + 1..end - 1], start + 1)?;
                        }
                    }
                }
                Op::Scan(motion) => {
                    let iteration_len = source_steps - 1;
                    source_steps = 1;
                    while self.tape.current() != 0 {
                        if let Some((lower, higher)) = self.tape.span(*motion) {
                            low = low.min(lower);
                            high = high.max(higher);
                            self.tape.shift(motion.end);
                            source_steps += iteration_len;
                        } else {
                            self.tape
                                .replay(&program.source[start + 1..end - 1], start + 1)?;
                        }
                    }
                }
            }
            let pointer_steps = match &instruction.op {
                Op::Linear { .. } | Op::Scan(_) => {
                    instruction.pointer_count * ((source_steps - 1) / (instruction.len as u64 - 1))
                }
                _ => instruction.pointer_count,
            };
            self.stats.pointer_steps += pointer_steps;
            self.stats.dispatches += 1;
            self.stats.source_steps += source_steps;
            self.stats.highest_cell = self.stats.highest_cell.max(high);
            observer.end(stamp, source_steps, pointer_steps, low, high);
            self.pc = next;
            remaining -= 1;
        }
        Ok(Stop::Finished)
    }
}
