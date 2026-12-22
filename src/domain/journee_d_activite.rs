use chrono::NaiveDate;

use super::day_label::day_label;
use super::{ActiviteDuDepot, ActivitesParDepot, Commit};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneeDActivite {
    date: NaiveDate,
    activities: ActivitesParDepot,
}

impl JourneeDActivite {
    pub fn from_commits(date: NaiveDate, commits: &[Commit]) -> Self {
        Self {
            date,
            activities: ActivitesParDepot::group(commits),
        }
    }

    pub fn date(&self) -> NaiveDate {
        self.date
    }

    pub fn is_on_day(&self, date: NaiveDate) -> bool {
        self.date == date
    }

    pub fn label(&self) -> String {
        day_label(self.date)
    }

    pub fn activities(&self) -> &[ActiviteDuDepot] {
        self.activities.activities()
    }

    pub fn commit_count(&self) -> usize {
        self.activities.commit_count()
    }

    pub fn is_empty(&self) -> bool {
        self.activities.is_empty()
    }
}
