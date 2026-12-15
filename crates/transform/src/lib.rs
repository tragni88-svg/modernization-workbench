//! Transformation rules: deterministic source-to-source rewrites.
//!
//! Determinism is a product requirement, not a style preference. The same
//! input and the same rule set must produce byte-identical output every run,
//! because customers audit migrations against this output.

/// A single rewrite rule. Phase 0 supports literal rewrites; the Phase 1
/// engine adds AST-aware rules that cannot touch strings or comments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub name: &'static str,
    pub from: &'static str,
    pub to: &'static str,
}

impl Rule {
    /// Applies the rule to every literal occurrence in the source.
    pub fn apply(&self, source: &str) -> String {
        source.replace(self.from, self.to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rename_rule_replaces_every_occurrence() {
        let rule = Rule {
            name: "rename-account-id",
            from: "ACCT-ID",
            to: "account_id",
        };

        let source = "MOVE ACCT-ID TO WS-ID.\nDISPLAY ACCT-ID.";
        let out = rule.apply(source);

        assert_eq!(out, "MOVE account_id TO WS-ID.\nDISPLAY account_id.");
    }

    #[test]
    fn applying_a_rule_twice_is_idempotent_when_no_match_remains() {
        let rule = Rule {
            name: "drop-legacy-prefix",
            from: "OLD_",
            to: "",
        };
        let once = rule.apply("OLD_ACCOUNT");
        let twice = rule.apply(&once);
        assert_eq!(once, twice);
    }
}
