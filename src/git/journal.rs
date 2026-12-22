use std::process::Command;

use chrono::{Days, Local, NaiveDate, NaiveTime, SecondsFormat, TimeZone};

/// `git stash` écrit de vrais commits, que `--all` parcourt : ce n'est pas du travail livré.
const EVERY_BRANCH: [&str; 2] = ["--exclude=refs/stash", "--all"];

/// Un lundi commence jusqu'à 26 h plus tôt à l'autre bout du monde ; la période écarte le surplus.
const TIMEZONE_MARGIN: Days = Days::new(2);

pub const SEPARATOR: char = '\x1f';

pub trait GitLog {
    fn last_commit_timestamp(&self, path: &str) -> Option<i64>;

    fn read_log(&self, path: &str, email: &str, since: NaiveDate) -> String;
}

#[derive(Debug, Default)]
pub struct CommandLineGitLog;

impl CommandLineGitLog {
    pub fn new() -> Self {
        Self
    }

    fn run(path: &str, arguments: &[String]) -> Option<String> {
        let output = Command::new("git")
            .args(arguments)
            .current_dir(path)
            .output()
            .ok()?;

        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Sur une date nue, git applique l'heure courante et perd les commits du matin.
    fn since_argument(since: NaiveDate) -> String {
        let midnight = (since - TIMEZONE_MARGIN).and_time(NaiveTime::MIN);

        Local.from_local_datetime(&midnight).earliest().map_or_else(
            || midnight.format("%Y-%m-%dT%H:%M:%S").to_string(),
            |moment| moment.to_rfc3339_opts(SecondsFormat::Secs, false),
        )
    }
}

impl GitLog for CommandLineGitLog {
    fn last_commit_timestamp(&self, path: &str) -> Option<i64> {
        let [without_stash, all] = EVERY_BRANCH;
        let arguments = ["log", without_stash, all, "-1", "--format=%ct"].map(String::from);

        Self::run(path, &arguments)?.trim().parse().ok()
    }

    fn read_log(&self, path: &str, email: &str, since: NaiveDate) -> String {
        let [without_stash, all] = EVERY_BRANCH;
        let arguments = [
            "log".to_owned(),
            without_stash.to_owned(),
            all.to_owned(),
            "--no-merges".to_owned(),
            "--regexp-ignore-case".to_owned(),
            "--fixed-strings".to_owned(),
            format!("--since={}", Self::since_argument(since)),
            format!("--format=%H{SEPARATOR}%aI{SEPARATOR}%s"),
            // git cherche dans « Nom <email> » : les chevrons écartent un email voisin.
            format!("--author=<{email}>"),
        ];

        Self::run(path, &arguments).unwrap_or_default()
    }
}
