use super::NiveauDIntensite;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntensiteDActivite {
    commit_count: usize,
    maximum: usize,
}

impl IntensiteDActivite {
    pub fn new(commit_count: usize, maximum: usize) -> Self {
        Self {
            commit_count,
            maximum,
        }
    }

    pub fn commit_count(&self) -> usize {
        self.commit_count
    }

    pub fn level(&self) -> NiveauDIntensite {
        NiveauDIntensite::from_counts(self.commit_count, self.maximum)
    }
}
