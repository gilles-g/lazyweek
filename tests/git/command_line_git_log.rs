use std::path::Path;
use std::process::Command;

use chrono::{DateTime, NaiveDate};
use lazyweek::git::{CommandLineGitLog, GitLog};
use tempfile::TempDir;

const JANE: &str = "jane@example.com";

const MONDAY_MORNING: &str = "2026-07-27T09:00:00+02:00";

struct GitDepot {
    root: TempDir,
}

impl GitDepot {
    fn new() -> Self {
        let depot = Self {
            root: TempDir::new().expect("dossier temporaire créable"),
        };
        depot.git(JANE, MONDAY_MORNING, &["init", "-q"]);

        depot
    }

    fn path(&self) -> String {
        self.root.path().to_string_lossy().into_owned()
    }

    fn commit(&self, email: &str, moment: &str, message: &str) {
        self.git(
            email,
            moment,
            &["commit", "-q", "--allow-empty", "-m", message],
        );
    }

    fn stash(&self, moment: &str) {
        std::fs::write(self.root.path().join("suivi"), "avant").expect("fichier créable");
        self.git(JANE, MONDAY_MORNING, &["add", "suivi"]);
        self.commit(JANE, MONDAY_MORNING, "feat: fichier suivi");
        std::fs::write(self.root.path().join("suivi"), "après").expect("fichier modifiable");
        self.git(JANE, moment, &["stash", "-q"]);
    }

    fn git(&self, email: &str, moment: &str, arguments: &[&str]) {
        let status = Command::new("git")
            .args(arguments)
            .current_dir(self.root.path())
            .env("GIT_CONFIG_GLOBAL", Path::new("/dev/null"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Someone")
            .env("GIT_AUTHOR_EMAIL", email)
            .env("GIT_AUTHOR_DATE", moment)
            .env("GIT_COMMITTER_NAME", "Someone")
            .env("GIT_COMMITTER_EMAIL", email)
            .env("GIT_COMMITTER_DATE", moment)
            .status()
            .expect("git est installé");

        assert!(status.success(), "git {arguments:?} a échoué");
    }

    fn subjects_of(&self, email: &str) -> Vec<String> {
        CommandLineGitLog::new()
            .read_log(&self.path(), email, monday())
            .lines()
            .filter_map(|line| line.rsplit('\x1f').next().map(str::to_owned))
            .collect()
    }
}

fn monday() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 7, 27).expect("date valide")
}

#[test]
fn it_should_not_count_a_stash_as_work() {
    let depot = GitDepot::new();
    depot.stash("2026-07-28T09:00:00+02:00");

    assert_eq!(vec!["feat: fichier suivi"], depot.subjects_of(JANE));
}

#[test]
fn it_should_not_let_a_stash_make_a_depot_look_active() {
    let depot = GitDepot::new();
    depot.stash("2026-07-28T09:00:00+02:00");

    let last_commit = DateTime::parse_from_rfc3339(MONDAY_MORNING).expect("horodatage lisible");

    assert_eq!(
        Some(last_commit.timestamp()),
        CommandLineGitLog::new().last_commit_timestamp(&depot.path()),
    );
}

#[test]
fn it_should_not_date_a_depot_without_commit() {
    let depot = GitDepot::new();

    assert_eq!(
        None,
        CommandLineGitLog::new().last_commit_timestamp(&depot.path()),
    );
}

#[test]
fn it_should_recognize_an_email_signed_with_capitals() {
    let depot = GitDepot::new();
    depot.commit("Jane@Example.com", MONDAY_MORNING, "fix: majuscules");

    assert_eq!(vec!["fix: majuscules"], depot.subjects_of(JANE));
}

#[test]
fn it_should_not_confuse_a_neighbouring_email() {
    let depot = GitDepot::new();
    depot.commit("mary-jane@example.com", MONDAY_MORNING, "fix: suffixe");
    depot.commit("jane@exampleXcom", MONDAY_MORNING, "fix: point");

    assert_eq!(Vec::<String>::new(), depot.subjects_of(JANE));
}

#[test]
fn it_should_not_count_everyone_when_the_email_is_empty() {
    let depot = GitDepot::new();
    depot.commit(JANE, MONDAY_MORNING, "fix: quelqu'un");

    assert_eq!(Vec::<String>::new(), depot.subjects_of(""));
}

#[test]
fn it_should_read_a_monday_commit_made_in_the_easternmost_timezone() {
    let depot = GitDepot::new();
    depot.commit(JANE, "2026-07-27T00:30:00+14:00", "fix: lundi à Kiritimati");

    assert_eq!(vec!["fix: lundi à Kiritimati"], depot.subjects_of(JANE));
}
