use std::cmp::Reverse;

use indexmap::IndexMap;

use super::{Commit, NatureDuTravail, NonEmpty, ReferenceTicket, SujetDeChantier};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chantier {
    subject: SujetDeChantier,
    commits: NonEmpty<Commit>,
}

impl Chantier {
    pub fn new(subject: SujetDeChantier, commits: NonEmpty<Commit>) -> Self {
        Self { subject, commits }
    }

    pub fn label(&self) -> &str {
        self.subject.label()
    }

    pub fn reference(&self) -> &str {
        self.subject.key()
    }

    pub fn is_linked_to_ticket(&self) -> bool {
        ReferenceTicket::is_present_in(self.subject.key())
    }

    pub fn commit_count(&self) -> usize {
        self.commits.len()
    }

    pub fn commits(&self) -> &NonEmpty<Commit> {
        &self.commits
    }

    pub fn dominant_nature(&self) -> NatureDuTravail {
        let mut occurrences: IndexMap<NatureDuTravail, usize> = IndexMap::new();

        for commit in &self.commits {
            *occurrences.entry(commit.nature()).or_default() += 1;
        }

        let mut ranked: Vec<_> = occurrences.into_iter().collect();
        ranked.sort_by_key(|(_, occurrence_count)| Reverse(*occurrence_count));

        ranked
            .first()
            .map(|(nature, _)| *nature)
            .expect("un chantier a au moins un commit, donc au moins une nature")
    }
}
