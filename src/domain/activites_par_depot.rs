use std::cmp::Reverse;

use indexmap::IndexMap;

use super::{ActiviteDuDepot, Commit, Depot};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivitesParDepot {
    activities: Vec<ActiviteDuDepot>,
}

impl ActivitesParDepot {
    pub fn group(commits: &[Commit]) -> Self {
        let mut by_depot: IndexMap<String, Vec<Commit>> = IndexMap::new();

        for commit in commits {
            by_depot
                .entry(commit.depot().path().to_owned())
                .or_default()
                .push(commit.clone());
        }

        let mut activities: Vec<ActiviteDuDepot> = by_depot
            .into_values()
            .filter_map(|grouped| {
                let depot = grouped.first()?.depot().clone();

                ActiviteDuDepot::from_commits(depot, &grouped)
            })
            .collect();

        activities.sort_by_key(|activity| Reverse(activity.commit_count()));

        Self { activities }
    }

    #[must_use]
    pub fn restricted_to(&self, depot: &Depot) -> Self {
        Self {
            activities: self
                .activities
                .iter()
                .filter(|activity| activity.depot() == depot)
                .cloned()
                .collect(),
        }
    }

    pub fn activities(&self) -> &[ActiviteDuDepot] {
        &self.activities
    }

    pub fn commits(&self) -> Vec<&Commit> {
        self.activities
            .iter()
            .flat_map(ActiviteDuDepot::commits)
            .collect()
    }

    pub fn commit_count(&self) -> usize {
        self.activities
            .iter()
            .map(ActiviteDuDepot::commit_count)
            .sum()
    }

    pub fn depot_count(&self) -> usize {
        self.activities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.activities.is_empty()
    }
}
