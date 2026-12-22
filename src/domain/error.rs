use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DomainError {
    InvalidWeekIdentifier(String),
    WeekOutsidePeriod(String),
    EmptyPeriod,
}

impl fmt::Display for DomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWeekIdentifier(given) => write!(
                formatter,
                "There is no week matching \"{given}\" (expected format: 2026-W31)",
            ),
            Self::WeekOutsidePeriod(week) => {
                write!(formatter, "Cannot read week {week}: outside the period")
            }
            Self::EmptyPeriod => write!(
                formatter,
                "Cannot build a period covering less than one week"
            ),
        }
    }
}

impl std::error::Error for DomainError {}
