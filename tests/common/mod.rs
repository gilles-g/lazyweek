#![allow(dead_code)]

use chrono::{DateTime, FixedOffset, NaiveDate};
use lazyweek::app::App;
use lazyweek::command::Command;
use lazyweek::domain::{
    ActiviteDuContributeur, Commit, Depot, MessageDeCommit, Periode, SemaineIso,
};

pub fn day(date: &str) -> NaiveDate {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("date de test lisible")
}

pub fn friday() -> NaiveDate {
    day("2026-07-31")
}

pub fn week(identifier: &str) -> SemaineIso {
    SemaineIso::from_identifier(identifier).expect("semaine existante")
}

pub fn commit(depot: &str, moment: &str, message: &str) -> Commit {
    let created_at =
        DateTime::<FixedOffset>::parse_from_str(&format!("{moment} +0200"), "%Y-%m-%d %H:%M %z")
            .expect("horodatage de test lisible");

    Commit::new(
        "0123456789abcdef",
        created_at,
        MessageDeCommit::new(message),
        Depot::new(depot, format!("/w/{depot}")),
    )
}

pub fn reference_commits() -> Vec<Commit> {
    let ticket = "feat(panier): recherche doublon prospect - SHOP-1715";

    vec![
        commit("boutique", "2026-07-31 10:00", ticket),
        commit("boutique", "2026-07-30 09:00", ticket),
        commit("boutique", "2026-07-29 09:00", "fix"),
        commit("vitrine", "2026-07-28 09:00", "Refonte page contact"),
        commit("boutique", "2026-07-22 09:00", "chore: dépendances"),
    ]
}

pub fn last_weeks(count: usize) -> Periode {
    Periode::last_weeks(friday(), count).expect("au moins une semaine")
}

pub fn activite_of(commits: &[Commit], period: &Periode) -> ActiviteDuContributeur {
    ActiviteDuContributeur::from_commits(commits, period)
}

pub fn app_reading(commits: &[Commit], depth: usize) -> App {
    let mut app = App::new(friday(), depth, week("2026-W31"));
    answer(&mut app, commits);

    app
}

pub fn answer(app: &mut App, commits: &[Commit]) {
    for period in app.take_request().unwrap_or_default() {
        app.receive(activite_of(commits, &period));
    }
}

pub fn press(app: &mut App, commands: &[Command]) {
    for command in commands {
        app.obey(*command, friday());
    }
}
