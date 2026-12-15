//! COBOL language front end.

/// The divisions of a COBOL program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivisionKind {
    Identification,
    Environment,
    Data,
    Procedure,
}

/// A division found in a COBOL source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Division {
    /// The type of division.
    pub kind: DivisionKind,
    /// The 1-based line number where the division header starts.
    pub line: usize,
}

/// Finds all division headers in the provided COBOL source text.
///
/// A division header is a line that begins (ignoring leading whitespace) with one
/// of the division names followed by "DIVISION", case-insensitive, and optionally
/// followed by a period or end of line.
pub fn find_divisions(source: &str) -> Vec<Division> {
    let mut divisions = Vec::new();

    for (i, line_text) in source.lines().enumerate() {
        let words: Vec<&str> = line_text.split_whitespace().collect();
        if words.len() < 2 {
            continue;
        }

        let first = words[0].to_ascii_lowercase();
        let second_full = words[1].to_ascii_lowercase();

        let kind = match first.as_str() {
            "identification" => Some(DivisionKind::Identification),
            "environment" => Some(DivisionKind::Environment),
            "data" => Some(DivisionKind::Data),
            "procedure" => Some(DivisionKind::Procedure),
            _ => None,
        };

        if let Some(kind) = kind {
            // The second word must be "division" or "division."
            if second_full == "division" {
                // It's a match if it's the end of the line or the next word starts with a period
                if words.len() == 2 || words[2].starts_with('.') {
                    divisions.push(Division { kind, line: i + 1 });
                }
            } else if second_full == "division." {
                // It's a match regardless of what follows (though usually nothing follows)
                divisions.push(Division { kind, line: i + 1 });
            }
        }
    }

    divisions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_all_four_divisions_in_order() {
        let source = "
IDENTIFICATION DIVISION.
PROGRAM-ID. HELLO.
ENVIRONMENT DIVISION.
DATA DIVISION.
PROCEDURE DIVISION.
";
        let found = find_divisions(source);
        assert_eq!(found.len(), 4);
        assert_eq!(found[0].kind, DivisionKind::Identification);
        assert_eq!(found[0].line, 2);
        assert_eq!(found[1].kind, DivisionKind::Environment);
        assert_eq!(found[1].line, 4);
        assert_eq!(found[2].kind, DivisionKind::Data);
        assert_eq!(found[2].line, 5);
        assert_eq!(found[3].kind, DivisionKind::Procedure);
        assert_eq!(found[3].line, 6);
    }

    #[test]
    fn handle_no_divisions() {
        let source = "not a cobol program";
        let found = find_divisions(source);
        assert!(found.is_empty());
    }

    #[test]
    fn handle_mixed_case_and_extra_spaces() {
        let source = "   IdEnTiFiCaTiOn    DiViSiOn   .  ";
        let found = find_divisions(source);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].kind, DivisionKind::Identification);
        assert_eq!(found[0].line, 1);
    }

    #[test]
    fn ignores_keywords_not_at_start() {
        let source = "COLUMN 7 * IDENTIFICATION DIVISION";
        let found = find_divisions(source);
        assert!(found.is_empty());
    }
}
