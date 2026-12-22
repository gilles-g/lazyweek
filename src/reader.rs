use crate::Configuration;
use crate::domain::{ActiviteDuContributeur, Contributeur, EspaceDeTravail, Periode};
use crate::git::{CommandLineGitLog, DepotDirectories, GitDepots};

pub struct ActiviteReader {
    depots: GitDepots<CommandLineGitLog>,
    workspace: EspaceDeTravail,
    contributor: Contributeur,
}

impl ActiviteReader {
    pub fn new(configuration: &Configuration) -> Self {
        Self {
            depots: GitDepots::new(CommandLineGitLog::new(), DepotDirectories::new()),
            workspace: configuration.workspace(),
            contributor: configuration.contributor(),
        }
    }

    pub fn read(&self, period: &Periode) -> ActiviteDuContributeur {
        ActiviteDuContributeur::from_depots(
            &self.depots,
            &self.workspace,
            &self.contributor,
            period,
        )
    }

    pub fn describe(&self) -> String {
        format!("{} · {}", self.contributor.email(), self.workspace.path())
    }
}
