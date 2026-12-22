use chrono::NaiveDate;
use lazyweek::domain::{Commit, Contributeur, Depot, Depots, Periode, SemaineIso};
use lazyweek::git::{DepotDirectories, GitDepots, GitLog, SEPARATOR};

struct FrozenGitLog {
    log: String,
}

impl GitLog for FrozenGitLog {
    fn last_commit_timestamp(&self, _path: &str) -> Option<i64> {
        Some(1)
    }

    fn read_log(&self, _path: &str, _email: &str, _since: NaiveDate) -> String {
        self.log.clone()
    }
}

fn log_of(commits: &[[&str; 3]]) -> String {
    let lines: Vec<String> = commits
        .iter()
        .map(|fields| fields.join(&SEPARATOR.to_string()))
        .collect();

    format!("{}\n", lines.join("\n"))
}

fn read_commits_of(log: &str) -> Vec<Commit> {
    let depots = GitDepots::new(
        FrozenGitLog {
            log: log.to_owned(),
        },
        DepotDirectories::new(),
    );

    depots.find_commits_of_depot(
        &Depot::new("boutique", "/home/someone/workspace/boutique"),
        &Contributeur::from_email("jane@example.com"),
        &Periode::for_week(SemaineIso::from_year_and_week(2026, 31).expect("semaine existante")),
    )
}

#[test]
fn it_should_read_a_commit_whose_subject_carries_accents() {
    let commits = read_commits_of(&log_of(&[[
        "1274ef9ba339dbf3163365de2af543cbe583a8cf",
        "2026-07-31T15:29:17+02:00",
        "feat: visibilité limitée pour un client - SHOP-1717",
    ]]));

    assert_eq!(1, commits.len());
    assert_eq!(
        "feat: visibilité limitée pour un client - SHOP-1717",
        commits[0].subject(),
    );
    assert_eq!("1274ef9", commits[0].short_hash());
}

#[test]
fn it_should_read_every_commit_of_the_log() {
    let commits = read_commits_of(&log_of(&[
        [
            "55cb6b1608f841fb808f2ef735dfb0751ff46297",
            "2026-07-30T14:48:03+02:00",
            "feat: création prospect automatique",
        ],
        [
            "2ed52e3d0aa0d49536aaf730bf81019902d85fae",
            "2026-07-30T11:41:16+02:00",
            "fix",
        ],
        [
            "9c016b749051034b8fffa365060efffcddfb0edc",
            "2026-07-30T11:38:29+00:00",
            "feat: sélecteur ayant droit",
        ],
    ]));

    assert_eq!(3, commits.len());
}

#[test]
fn it_should_ignore_a_malformed_line() {
    assert_eq!(
        Vec::<Commit>::new(),
        read_commits_of("une ligne sans séparateur\n")
    );
}

#[test]
fn it_should_ignore_an_empty_log() {
    assert_eq!(Vec::<Commit>::new(), read_commits_of(""));
}

#[test]
fn it_should_keep_the_offset_the_commit_was_made_in() {
    let commits = read_commits_of(&log_of(&[[
        "9c016b749051034b8fffa365060efffcddfb0edc",
        "2026-07-30T23:30:00+00:00",
        "fix: tard le soir",
    ]]));

    assert_eq!(
        NaiveDate::from_ymd_opt(2026, 7, 30).expect("date valide"),
        commits[0].day(),
    );
}
