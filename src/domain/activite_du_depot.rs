use std::cmp::Reverse;

use indexmap::IndexMap;

use super::{Chantier, Commit, Depot, NonEmpty};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiviteDuDepot {
    depot: Depot,
    chantiers: NonEmpty<Chantier>,
}

impl ActiviteDuDepot {
    pub fn from_commits(depot: Depot, commits: &[Commit]) -> Option<Self> {
        let mut by_subject: IndexMap<String, Vec<Commit>> = IndexMap::new();

        for commit in commits {
            by_subject
                .entry(commit.chantier_subject().key().to_owned())
                .or_default()
                .push(commit.clone());
        }

        let chantiers: Vec<Chantier> = by_subject
            .into_values()
            .filter_map(|grouped| {
                let subject = grouped.first()?.chantier_subject();

                Some(Chantier::new(subject, NonEmpty::from_vec(grouped)?))
            })
            .collect();

        Some(Self {
            depot,
            chantiers: NonEmpty::from_vec(chantiers)?
                .sorted_by(|left, right| right.commit_count().cmp(&left.commit_count())),
        })
    }

    pub fn depot(&self) -> &Depot {
        &self.depot
    }

    pub fn chantiers(&self) -> &NonEmpty<Chantier> {
        &self.chantiers
    }

    pub fn commits(&self) -> Vec<&Commit> {
        let mut commits: Vec<&Commit> = self
            .chantiers
            .iter()
            .flat_map(|chantier| chantier.commits().iter())
            .collect();

        commits.sort_by_key(|commit| Reverse(commit.created_at()));

        commits
    }

    pub fn commit_count(&self) -> usize {
        self.chantiers.iter().map(Chantier::commit_count).sum()
    }
}
