//! Migration engine: turns an analysis request into an ordered migration plan
//! and runs it target by target. The engine owns job state; it never parses or
//! rewrites source itself — that belongs to `mw-parsers` and `mw-transform`.

/// One unit of work in a migration: a file, a module, or a whole project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationTarget {
    /// Path relative to the project root.
    pub path: String,
    /// Language identifier, as reported by `mw_parsers::Language`.
    pub language: String,
}

/// Ordered list of targets the engine will process.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MigrationPlan {
    pub targets: Vec<MigrationTarget>,
}

impl MigrationPlan {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, path: impl Into<String>, language: impl Into<String>) {
        self.targets.push(MigrationTarget {
            path: path.into(),
            language: language.into(),
        });
    }

    pub fn is_empty(&self) -> bool {
        self.targets.is_empty()
    }

    pub fn len(&self) -> usize {
        self.targets.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_plan_is_empty() {
        let plan = MigrationPlan::new();
        assert!(plan.is_empty());
        assert_eq!(plan.len(), 0);
    }

    #[test]
    fn adding_targets_keeps_their_order() {
        let mut plan = MigrationPlan::new();
        plan.add("src/legacy/ACCTPROC.cbl", "cobol");
        plan.add("src/legacy/AccountService.java", "java");

        assert_eq!(plan.len(), 2);
        assert_eq!(plan.targets[0].path, "src/legacy/ACCTPROC.cbl");
        assert_eq!(plan.targets[1].language, "java");
    }
}
