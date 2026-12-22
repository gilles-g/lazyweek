use chrono::{DateTime, FixedOffset, NaiveDate};

use super::{Depot, MessageDeCommit, NatureDuTravail, SemaineIso, SujetDeChantier};

const SHORT_HASH_LENGTH: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commit {
    hash: String,
    created_at: DateTime<FixedOffset>,
    message: MessageDeCommit,
    depot: Depot,
}

impl Commit {
    pub fn new(
        hash: impl Into<String>,
        created_at: DateTime<FixedOffset>,
        message: MessageDeCommit,
        depot: Depot,
    ) -> Self {
        Self {
            hash: hash.into(),
            created_at,
            message,
            depot,
        }
    }

    pub fn short_hash(&self) -> String {
        self.hash.chars().take(SHORT_HASH_LENGTH).collect()
    }

    pub fn created_at(&self) -> DateTime<FixedOffset> {
        self.created_at
    }

    pub fn day(&self) -> NaiveDate {
        self.created_at.date_naive()
    }

    pub fn subject(&self) -> &str {
        self.message.subject()
    }

    pub fn depot(&self) -> &Depot {
        &self.depot
    }

    pub fn week(&self) -> SemaineIso {
        SemaineIso::from_date(self.day())
    }

    pub fn is_on_day(&self, day: NaiveDate) -> bool {
        self.day() == day
    }

    pub fn chantier_subject(&self) -> SujetDeChantier {
        self.message.chantier_subject()
    }

    pub fn nature(&self) -> NatureDuTravail {
        self.message.nature()
    }
}
