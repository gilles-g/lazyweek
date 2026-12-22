use super::{ActiviteDuDepot, ActivitesParDepot, Commit, Depot, JourneeDActivite, SemaineIso};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemaineDActivite {
    week: SemaineIso,
    activities: ActivitesParDepot,
}

impl SemaineDActivite {
    pub fn from_commits(week: SemaineIso, commits: &[Commit]) -> Self {
        Self {
            week,
            activities: ActivitesParDepot::group(commits),
        }
    }

    #[must_use]
    pub fn restricted_to(&self, depot: &Depot) -> Self {
        Self {
            week: self.week,
            activities: self.activities.restricted_to(depot),
        }
    }

    pub fn week(&self) -> SemaineIso {
        self.week
    }

    pub fn activities(&self) -> &[ActiviteDuDepot] {
        self.activities.activities()
    }

    pub fn daily_breakdown(&self) -> [JourneeDActivite; 7] {
        let commits = self.activities.commits();

        self.week.days().map(|date| {
            let of_the_day: Vec<Commit> = commits
                .iter()
                .filter(|commit| commit.is_on_day(date))
                .map(|commit| (*commit).clone())
                .collect();

            JourneeDActivite::from_commits(date, &of_the_day)
        })
    }

    pub fn commit_count(&self) -> usize {
        self.activities.commit_count()
    }

    pub fn touched_depot_count(&self) -> usize {
        self.activities.depot_count()
    }
}
