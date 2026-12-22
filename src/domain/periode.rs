use chrono::NaiveDate;

use super::{DomainError, NonEmpty, SemaineIso};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Periode {
    weeks: NonEmpty<SemaineIso>,
}

impl Periode {
    pub fn last_weeks(ending_on: NaiveDate, count: usize) -> Result<Self, DomainError> {
        if count < 1 {
            return Err(DomainError::EmptyPeriod);
        }

        let mut week = SemaineIso::from_date(ending_on);
        let mut weeks = Vec::with_capacity(count);

        for _ in 0..count {
            weeks.push(week);
            week = week.previous();
        }

        Ok(Self {
            weeks: NonEmpty::from_vec(weeks).expect("count vaut au moins 1"),
        })
    }

    pub fn for_week(week: SemaineIso) -> Self {
        Self {
            weeks: NonEmpty::new(week, vec![]),
        }
    }

    pub fn weeks(&self) -> &NonEmpty<SemaineIso> {
        &self.weeks
    }

    pub fn week_count(&self) -> usize {
        self.weeks.len()
    }

    pub fn start(&self) -> NaiveDate {
        self.weeks.last().start()
    }

    pub fn contains(&self, week: SemaineIso) -> bool {
        self.weeks.iter().any(|known| *known == week)
    }
}
