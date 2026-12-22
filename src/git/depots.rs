use std::cmp::Reverse;

use chrono::DateTime;

use super::directories::DepotDirectories;
use super::journal::{GitLog, SEPARATOR};
use crate::domain::{
    Commit, Contributeur, Depot, Depots, EspaceDeTravail, MessageDeCommit, Periode,
};

const FIELDS_PER_LINE: usize = 3;

pub struct GitDepots<G: GitLog> {
    git_log: G,
    directories: DepotDirectories,
}

impl<G: GitLog> GitDepots<G> {
    pub fn new(git_log: G, directories: DepotDirectories) -> Self {
        Self {
            git_log,
            directories,
        }
    }

    fn name_of(path: &str, root: &str) -> String {
        let depot = std::path::Path::new(path);
        let name = depot.strip_prefix(root).map_or_else(
            |_| path.to_owned(),
            |relative| {
                relative
                    .components()
                    .map(|component| component.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>()
                    .join("/")
            },
        );

        if name.is_empty() {
            return depot.file_name().map_or_else(
                || path.to_owned(),
                |base| base.to_string_lossy().into_owned(),
            );
        }

        name
    }
}

impl<G: GitLog> Depots for GitDepots<G> {
    fn find_most_recently_active(&self, workspace: &EspaceDeTravail) -> Vec<Depot> {
        let mut dated: Vec<(String, i64)> = self
            .directories
            .find_under(workspace)
            .into_iter()
            .filter_map(|path| {
                let timestamp = self.git_log.last_commit_timestamp(&path)?;

                Some((path, timestamp))
            })
            .collect();

        dated.sort_by_key(|(_, timestamp)| Reverse(*timestamp));

        dated
            .into_iter()
            .map(|(path, _)| Depot::new(Self::name_of(&path, workspace.path()), path))
            .collect()
    }

    fn find_commits_of_depot(
        &self,
        depot: &Depot,
        contributor: &Contributeur,
        period: &Periode,
    ) -> Vec<Commit> {
        let log = self
            .git_log
            .read_log(depot.path(), contributor.email(), period.start());

        log.trim()
            .lines()
            .filter_map(|line| {
                let fields: Vec<&str> = line.split(SEPARATOR).collect();

                if fields.len() != FIELDS_PER_LINE {
                    return None;
                }

                let created_at = DateTime::parse_from_rfc3339(fields[1]).ok()?;

                Some(Commit::new(
                    fields[0],
                    created_at,
                    MessageDeCommit::new(fields[2]),
                    depot.clone(),
                ))
            })
            .collect()
    }
}
