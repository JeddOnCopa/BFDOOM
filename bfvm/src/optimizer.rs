use crate::ir::{Edit, Motion, Op};
use std::collections::BTreeMap;

pub(crate) fn straight(byte: u8) -> bool {
    matches!(byte, b'>' | b'<' | b'+' | b'-')
}

fn effects(source: &[u8]) -> (Motion, BTreeMap<isize, u8>) {
    let mut motion = Motion::default();
    let mut edits = BTreeMap::<isize, u8>::new();
    for &byte in source {
        match byte {
            b'>' => {
                motion.end += 1;
                motion.high = motion.high.max(motion.end);
            }
            b'<' => {
                motion.end -= 1;
                motion.low = motion.low.min(motion.end);
            }
            b'+' | b'-' => {
                let delta = edits.entry(motion.end).or_default();
                *delta = delta.wrapping_add(if byte == b'+' { 1 } else { 255 });
            }
            _ => unreachable!("only a straight-line source span"),
        }
    }
    edits.retain(|_, delta| *delta != 0);
    (motion, edits)
}

fn encode(edits: BTreeMap<isize, u8>) -> Box<[Edit]> {
    edits
        .into_iter()
        .map(|(offset, delta)| Edit { offset, delta })
        .collect()
}

pub(crate) fn block(source: &[u8]) -> Op {
    let (motion, edits) = effects(source);
    if motion.low == 0 && motion.high == 0 {
        Op::Add(edits.get(&0).copied().unwrap_or(0))
    } else if edits.is_empty() {
        Op::Shift(motion)
    } else {
        Op::Block {
            motion,
            edits: encode(edits),
        }
    }
}

pub(crate) fn fold_loop(body: &[u8]) -> Option<Op> {
    let (motion, mut edits) = effects(body);
    if motion.end != 0 {
        return body
            .iter()
            .all(|&byte| matches!(byte, b'<' | b'>'))
            .then_some(Op::Scan(motion));
    }
    let delta = edits.remove(&0)?;
    if delta % 2 == 0 {
        return None;
    }
    // An odd residue has an inverse modulo 256. Multiply by -inverse to
    // obtain the exact iteration count for each possible initial byte.
    let inverse = (1..=255u8)
        .step_by(2)
        .find(|&n| delta.wrapping_mul(n) == 255)
        .expect("odd delta is invertible");
    if motion.low == 0 && motion.high == 0 {
        Some(Op::Clear { inverse })
    } else {
        Some(Op::Linear {
            motion,
            inverse,
            edits: encode(edits),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{block, fold_loop};
    use crate::ir::Op;

    #[test]
    fn pure_blocks_cancel_writes_without_losing_pointer_excursions() {
        assert!(matches!(block(b"+-"), Op::Add(0)));
        assert!(
            matches!(block(b">+<+>++<"), Op::Block { motion, .. } if motion.end == 0 && motion.high == 1)
        );
        assert!(matches!(block(b"><"), Op::Shift(motion) if motion.end == 0 && motion.high == 1));
    }

    #[test]
    fn only_terminating_counter_deltas_are_folded() {
        assert!(matches!(fold_loop(b"+"), Some(Op::Clear { inverse: 255 })));
        assert!(fold_loop(b"++").is_none());
        assert!(matches!(fold_loop(b">>>"), Some(Op::Scan(motion)) if motion.end == 3));
    }
}
