use indexmap::IndexMap;

use super::{
    Commit, Contributeur, Depot, DomainError, EspaceDeTravail, GrilleDActivite, NonEmpty, Periode,
    SemaineDActivite, SemaineIso,
};

pub trait Depots {
    fn find_most_recently_active(&self, workspace: &EspaceDeTravail) -> Vec<Depot>;

    fn find_commits_of_depot(
        &self,
        depot: &Depot,
        contributor: &Contributeur,
        period: &Periode,
    ) -> Vec<Commit>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiviteDuContributeur {
    period: Periode,
    weeks: NonEmpty<SemaineDActivite>,
}

impl ActiviteDuContributeur {
    pub fn from_depots(
        depots: &dyn Depots,
        workspace: &EspaceDeTravail,
        contributor: &Contributeur,
        period: &Periode,
    ) -> Self {
        let commits: Vec<Commit> = depots
            .find_most_recently_active(workspace)
            .iter()
            .flat_map(|depot| depots.find_commits_of_depot(depot, contributor, period))
            .collect();

        Self::from_commits(&commits, period)
    }

    pub fn from_commits(commits: &[Commit], period: &Periode) -> Self {
        let mut by_week: IndexMap<SemaineIso, Vec<Commit>> = IndexMap::new();

        for commit in commits {
            let week = commit.week();

            if !period.contains(week) {
                continue;
            }

            by_week.entry(week).or_default().push(commit.clone());
        }

        let weeks: Vec<SemaineDActivite> = period
            .weeks()
            .iter()
            .map(|week| {
                let of_the_week = by_week.get(week).map_or(&[][..], Vec::as_slice);

                SemaineDActivite::from_commits(*week, of_the_week)
            })
            .collect();

        Self {
            period: period.clone(),
            weeks: NonEmpty::from_vec(weeks).expect("une période couvre au moins une semaine"),
        }
    }

    pub fn period(&self) -> &Periode {
        &self.period
    }

    pub fn weeks(&self) -> &NonEmpty<SemaineDActivite> {
        &self.weeks
    }

    pub fn week_of(&self, searched: SemaineIso) -> Result<&SemaineDActivite, DomainError> {
        self.weeks
            .iter()
            .find(|week| week.week() == searched)
            .ok_or_else(|| DomainError::WeekOutsidePeriod(searched.identifier()))
    }

    pub fn commit_count(&self) -> usize {
        self.weeks.iter().map(SemaineDActivite::commit_count).sum()
    }

    pub fn grid(&self) -> GrilleDActivite {
        let mut counters: IndexMap<String, IndexMap<SemaineIso, usize>> = IndexMap::new();

        for week in &self.weeks {
            for activity in week.activities() {
                counters
                    .entry(activity.depot().name().to_owned())
                    .or_default()
                    .insert(week.week(), activity.commit_count());
            }
        }

        GrilleDActivite::new(
            self.depots_by_activity(),
            self.period.weeks().clone(),
            counters,
        )
    }

    fn depots_by_activity(&self) -> Vec<Depot> {
        let mut depots: IndexMap<String, Depot> = IndexMap::new();
        let mut totals: IndexMap<String, usize> = IndexMap::new();

        for week in &self.weeks {
            for activity in week.activities() {
                let name = activity.depot().name().to_owned();

                depots.insert(name.clone(), activity.depot().clone());
                *totals.entry(name).or_default() += activity.commit_count();
            }
        }

        let mut ordered: Vec<Depot> = depots.into_values().collect();
        ordered.sort_by(|left, right| {
            let left_total = totals.get(left.name()).copied().unwrap_or_default();
            let right_total = totals.get(right.name()).copied().unwrap_or_default();

            right_total.cmp(&left_total)
        });

        ordered
    }
}
