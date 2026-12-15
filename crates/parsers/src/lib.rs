//! Language front ends. Each parser turns source text into a syntax tree the
//! rest of the pipeline can analyze. Phase 0 ships detection only; the COBOL
//! and Java parsers land in Phase 1 (see Squad Relic's tickets).

pub mod cobol;
pub use cobol::{find_divisions, Division, DivisionKind};

/// Languages the platform can ingest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Cobol,
    Java,
    TypeScript,
    CSharp,
}

impl Language {
    /// Detects the language from a file extension. Case-insensitive, and
    /// tolerant of a leading dot.
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "cob" | "cbl" | "cpy" => Some(Self::Cobol),
            "java" => Some(Self::Java),
            "ts" | "tsx" | "js" | "jsx" => Some(Self::TypeScript),
            "cs" => Some(Self::CSharp),
            _ => None,
        }
    }

    /// The identifier used in migration plans and reports.
    pub fn id(self) -> &'static str {
        match self {
            Self::Cobol => "cobol",
            Self::Java => "java",
            Self::TypeScript => "typescript",
            Self::CSharp => "csharp",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_cobol_extensions_in_any_case() {
        assert_eq!(Language::from_extension("cob"), Some(Language::Cobol));
        assert_eq!(Language::from_extension(".CBL"), Some(Language::Cobol));
        assert_eq!(Language::from_extension("cpy"), Some(Language::Cobol));
    }

    #[test]
    fn detects_the_other_three_languages() {
        assert_eq!(Language::from_extension("java"), Some(Language::Java));
        assert_eq!(Language::from_extension("tsx"), Some(Language::TypeScript));
        assert_eq!(Language::from_extension("cs"), Some(Language::CSharp));
    }

    #[test]
    fn unknown_extensions_are_none() {
        assert_eq!(Language::from_extension("md"), None);
        assert_eq!(Language::from_extension(""), None);
    }
}
