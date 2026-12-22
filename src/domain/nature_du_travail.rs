#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NatureDuTravail {
    Feature,
    Fix,
    Maintenance,
    Refactoring,
    Documentation,
    Tests,
    Other,
}

impl NatureDuTravail {
    pub fn from_prefix(prefix: &str) -> Self {
        match prefix.trim().to_lowercase().as_str() {
            "feat" | "feature" | "gestion" => Self::Feature,
            "fix" | "hotfix" | "bugfix" | "correctif" => Self::Fix,
            "chore" | "ci" | "build" | "deps" | "config" | "release" => Self::Maintenance,
            "refactor" | "perf" | "style" => Self::Refactoring,
            "doc" | "docs" => Self::Documentation,
            "test" | "tests" => Self::Tests,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Feature => "Feature",
            Self::Fix => "Fix",
            Self::Maintenance => "Maintenance",
            Self::Refactoring => "Refactoring",
            Self::Documentation => "Documentation",
            Self::Tests => "Tests",
            Self::Other => "Other",
        }
    }
}
