#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NiveauDIntensite {
    None,
    Low,
    Medium,
    High,
}

impl NiveauDIntensite {
    pub fn from_counts(commit_count: usize, maximum: usize) -> Self {
        if commit_count < 1 || maximum < 1 {
            return Self::None;
        }

        let tripled = 3 * commit_count;

        if tripled <= maximum {
            Self::Low
        } else if tripled <= 2 * maximum {
            Self::Medium
        } else {
            Self::High
        }
    }
}
