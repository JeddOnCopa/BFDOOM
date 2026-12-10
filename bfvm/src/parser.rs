/// Keep the eight commands. Diagnostics refer to zero-based indices here.
pub fn parse(source: &[u8]) -> Vec<u8> {
    source
        .iter()
        .copied()
        .filter(|byte| b"><+-.,[]".contains(byte))
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_the_eight_source_bytes_are_retained() {
        assert_eq!(super::parse(b"letters \xff > [ + - ] < ,.\n"), b">[+-]<,.");
    }
}
