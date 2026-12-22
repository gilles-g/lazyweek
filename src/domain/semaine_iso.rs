use chrono::{Datelike, Days, NaiveDate, Weekday};

use super::DomainError;
use super::day_label::day_label;

const DAYS_PER_WEEK: u64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SemaineIso {
    monday: NaiveDate,
}

impl SemaineIso {
    pub fn from_date(date: NaiveDate) -> Self {
        let rank = u64::from(date.weekday().num_days_from_monday());

        Self {
            monday: date - Days::new(rank),
        }
    }

    pub fn from_year_and_week(year: i32, number: u32) -> Option<Self> {
        NaiveDate::from_isoywd_opt(year, number, Weekday::Mon).map(|monday| Self { monday })
    }

    pub fn from_identifier(identifier: &str) -> Result<Self, DomainError> {
        let refused = || DomainError::InvalidWeekIdentifier(identifier.to_owned());
        let (year, number) = identifier.trim().split_once("-W").ok_or_else(refused)?;

        let year = year.parse::<i32>().map_err(|_| refused())?;
        let number = number.parse::<u32>().map_err(|_| refused())?;

        Self::from_year_and_week(year, number).ok_or_else(refused)
    }

    pub fn year(&self) -> i32 {
        self.monday.iso_week().year()
    }

    pub fn number(&self) -> u32 {
        self.monday.iso_week().week()
    }

    pub fn identifier(&self) -> String {
        format!("{}-W{:02}", self.year(), self.number())
    }

    pub fn short_label(&self) -> String {
        format!("W{:02}", self.number())
    }

    pub fn start(&self) -> NaiveDate {
        self.monday
    }

    pub fn end(&self) -> NaiveDate {
        self.monday + Days::new(DAYS_PER_WEEK - 1)
    }

    pub fn days(&self) -> [NaiveDate; 7] {
        std::array::from_fn(|rank| self.monday + Days::new(rank as u64))
    }

    pub fn label(&self) -> String {
        format!("{} → {}", day_label(self.start()), day_label(self.end()))
    }

    #[must_use]
    pub fn previous(&self) -> Self {
        Self {
            monday: self.monday - Days::new(DAYS_PER_WEEK),
        }
    }

    #[must_use]
    pub fn next(&self) -> Self {
        Self {
            monday: self.monday + Days::new(DAYS_PER_WEEK),
        }
    }

    pub fn starts_after(&self, date: NaiveDate) -> bool {
        self.monday > date
    }
}
