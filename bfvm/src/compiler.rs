use crate::{
    diagnostics::Error,
    ir::{Instruction, Op, Program},
    optimizer, parser,
};

/// Compile generic Brainfuck. Normalized source is retained for precise bounds faults.
pub fn compile(source: &[u8]) -> Result<Program, Error> {
    compile_with_boundaries(source, &[])
}

/// Boundaries are normalized source offsets. The profiler uses them to prevent
/// fused instructions from straddling separately attributed regions.
pub fn compile_with_boundaries(source: &[u8], boundaries: &[usize]) -> Result<Program, Error> {
    let source = parser::parse(source);
    let mut code: Vec<Instruction> = Vec::new();
    let mut openings = Vec::new();
    let mut pc = 0;
    let mut limits = boundaries.iter().copied().peekable();
    while pc < source.len() {
        while limits.peek().is_some_and(|&position| position <= pc) {
            limits.next();
        }
        let limit = limits
            .peek()
            .copied()
            .unwrap_or(source.len())
            .min(source.len());
        let start = pc;
        pc += 1;
        let op = match source[start] {
            byte if optimizer::straight(byte) => {
                while pc < limit && optimizer::straight(source[pc]) {
                    pc += 1;
                }
                optimizer::block(&source[start..pc])
            }
            b'[' => {
                let mut close = pc;
                while close < limit && optimizer::straight(source[close]) {
                    close += 1;
                }
                let folded = if close < limit && source[close] == b']' {
                    optimizer::fold_loop(&source[pc..close])
                } else {
                    None
                };
                if let Some(op) = folded {
                    pc = close + 1;
                    op
                } else {
                    openings.push(code.len());
                    Op::JumpZero(0)
                }
            }
            b']' => {
                let opening = openings.pop().ok_or(Error::Unmatched {
                    opcode: b']',
                    offset: start,
                })?;
                code[opening].op = Op::JumpZero(code.len() + 1);
                Op::JumpNonzero(opening + 1)
            }
            b'.' => Op::Output,
            b',' => Op::Input,
            _ => unreachable!("parser removes comments"),
        };
        code.push(Instruction {
            op,
            start,
            len: pc - start,
            pointer_count: source[start..pc]
                .iter()
                .filter(|&&op| matches!(op, b'>' | b'<'))
                .count() as u64,
        });
    }
    if let Some(opening) = openings.pop() {
        return Err(Error::Unmatched {
            opcode: b'[',
            offset: code[opening].start,
        });
    }
    Ok(Program { source, code })
}
