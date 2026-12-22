use crate::config::MAX_WEEK_COUNT;
use crate::domain::SemaineIso;
use clap::Parser;

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Arguments {
    #[arg(
        long,
        value_name = "N",
        value_parser = week_count,
        help = "Number of weeks in the grid, from 1 to 52",
    )]
    pub weeks: Option<usize>,

    #[arg(
        long,
        value_name = "WEEK",
        value_parser = SemaineIso::from_identifier,
        help = "Week to open, such as 2026-W31",
    )]
    pub week: Option<SemaineIso>,
}

fn week_count(given: &str) -> Result<usize, String> {
    given
        .parse()
        .ok()
        .filter(|count| (1..=MAX_WEEK_COUNT).contains(count))
        .ok_or_else(|| format!("expected a number from 1 to {MAX_WEEK_COUNT}"))
}
