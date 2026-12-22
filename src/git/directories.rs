use std::path::Path;

use walkdir::{DirEntry, WalkDir};

use crate::domain::EspaceDeTravail;

const MAX_DEPTH: usize = 4;

#[derive(Debug, Default)]
pub struct DepotDirectories;

impl DepotDirectories {
    pub fn new() -> Self {
        Self
    }

    pub fn find_under(&self, workspace: &EspaceDeTravail) -> Vec<String> {
        if !Path::new(workspace.path()).is_dir() {
            return vec![];
        }

        let mut depots: Vec<String> = WalkDir::new(workspace.path())
            .min_depth(1)
            .max_depth(MAX_DEPTH)
            .into_iter()
            .filter_entry(|entry| Self::is_worth_descending(entry, workspace))
            .filter_map(Result::ok)
            // Un `.git` fichier est celui d'un worktree : ses commits compteraient deux fois.
            .filter(|entry| entry.file_name() == ".git" && entry.file_type().is_dir())
            .filter_map(|entry| {
                entry
                    .path()
                    .parent()
                    .map(|depot| depot.to_string_lossy().into_owned())
            })
            .collect();

        depots.sort();

        depots
    }

    fn is_worth_descending(entry: &DirEntry, workspace: &EspaceDeTravail) -> bool {
        let is_the_workspace = entry.depth() == 0;
        let name = entry.file_name().to_string_lossy();

        is_the_workspace || name == ".git" || !workspace.excludes(&name)
    }
}
