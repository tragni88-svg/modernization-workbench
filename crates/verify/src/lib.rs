//! Verification: proves a transformation preserved behavior, or reports where
//! it did not. Phase 0 compares normalized text; Phase 2 adds generated tests
//! and runtime equivalence checks.

/// Compares two sources ignoring trailing whitespace and line-ending style.
/// A migration that only changes formatting should still verify as equal.
pub fn normalized_eq(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

fn normalize(source: &str) -> Vec<String> {
    source
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn line_endings_and_trailing_spaces_do_not_count_as_changes() {
        assert!(normalized_eq("a\nb\n", "a\r\nb\r\n"));
        assert!(normalized_eq("MOVE X TO Y.   ", "MOVE X TO Y."));
    }

    #[test]
    fn real_changes_are_caught() {
        assert!(!normalized_eq("MOVE X TO Y.", "MOVE X TO Z."));
        assert!(!normalized_eq("a\nb", "a\nb\nc"));
    }
}
