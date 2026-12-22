use indexmap::IndexMap;

use super::{Depot, IntensiteDActivite, NonEmpty, SemaineIso};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrilleDActivite {
    depots: Vec<Depot>,
    weeks: NonEmpty<SemaineIso>,
    counters: IndexMap<String, IndexMap<SemaineIso, usize>>,
}

impl GrilleDActivite {
    pub fn new(
        depots: Vec<Depot>,
        weeks: NonEmpty<SemaineIso>,
        counters: IndexMap<String, IndexMap<SemaineIso, usize>>,
    ) -> Self {
        Self {
            depots,
            weeks,
            counters,
        }
    }

    pub fn depots(&self) -> &[Depot] {
        &self.depots
    }

    pub fn weeks(&self) -> &NonEmpty<SemaineIso> {
        &self.weeks
    }

    pub fn commit_count(&self, depot: &Depot, week: SemaineIso) -> usize {
        self.counters
            .get(depot.name())
            .and_then(|by_week| by_week.get(&week))
            .copied()
            .unwrap_or_default()
    }

    pub fn intensity(&self, depot: &Depot, week: SemaineIso) -> IntensiteDActivite {
        IntensiteDActivite::new(self.commit_count(depot, week), self.maximum())
    }

    pub fn week_total(&self, week: SemaineIso) -> usize {
        self.depots
            .iter()
            .map(|depot| self.commit_count(depot, week))
            .sum()
    }

    pub fn maximum(&self) -> usize {
        self.counters
            .values()
            .flat_map(IndexMap::values)
            .copied()
            .max()
            .unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.depots.is_empty()
    }
}
