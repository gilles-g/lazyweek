use std::fmt;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::domain::{Contributeur, DossiersExclus, EspaceDeTravail};

const CONFIG_PATH_VARIABLE: &str = "LAZYWEEK_CONFIG";

const DEFAULT_WEEK_COUNT: usize = 12;

pub const MAX_WEEK_COUNT: usize = 52;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Configuration {
    workspace: String,
    contributor: String,
    #[serde(default = "default_week_count")]
    week_count: usize,
    #[serde(default)]
    excluded_directories: Vec<String>,
}

fn default_week_count() -> usize {
    DEFAULT_WEEK_COUNT
}

impl Configuration {
    pub fn load_or_create() -> Result<Self, ConfigError> {
        let path = Self::file_path()?;

        if path.is_file() {
            return Self::read_from(&path);
        }

        let deduced = Self::deduced();
        deduced.write_to(&path)?;

        Ok(deduced)
    }

    pub fn verified(self) -> Result<Self, ConfigError> {
        if self.contributor.trim().is_empty() {
            return Err(ConfigError::NoContributor);
        }

        if !Path::new(&self.workspace).is_dir() {
            return Err(ConfigError::MissingWorkspace(self.workspace));
        }

        if !(1..=MAX_WEEK_COUNT).contains(&self.week_count) {
            return Err(ConfigError::WeekCountOutOfRange(self.week_count));
        }

        Ok(self)
    }

    pub fn file_path() -> Result<PathBuf, ConfigError> {
        if let Some(imposed) = std::env::var_os(CONFIG_PATH_VARIABLE) {
            return Ok(PathBuf::from(imposed));
        }

        dirs::config_dir()
            .map(|base| base.join("lazyweek").join("config.toml"))
            .ok_or(ConfigError::NoConfigDirectory)
    }

    pub fn workspace(&self) -> EspaceDeTravail {
        EspaceDeTravail::new(
            self.workspace.clone(),
            DossiersExclus::new(self.excluded_directories.clone()),
        )
    }

    pub fn contributor(&self) -> Contributeur {
        Contributeur::from_email(&self.contributor)
    }

    pub fn default_week_count(&self) -> usize {
        self.week_count
    }

    fn read_from(path: &Path) -> Result<Self, ConfigError> {
        let content = std::fs::read_to_string(path).map_err(ConfigError::Unreadable)?;

        Self::from_toml(&content)
    }

    fn from_toml(content: &str) -> Result<Self, ConfigError> {
        toml::from_str(content).map_err(|failure| ConfigError::Malformed(failure.to_string()))
    }

    fn to_toml(&self) -> Result<String, ConfigError> {
        toml::to_string_pretty(self).map_err(|failure| ConfigError::Malformed(failure.to_string()))
    }

    fn write_to(&self, path: &Path) -> Result<(), ConfigError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(ConfigError::Unwritable)?;
        }

        std::fs::write(path, self.to_toml()?).map_err(ConfigError::Unwritable)
    }

    fn deduced() -> Self {
        let workspace = dirs::home_dir().map_or_else(String::new, |home| {
            home.join("workspace").to_string_lossy().into_owned()
        });

        Self {
            workspace,
            contributor: Self::git_email().unwrap_or_default(),
            week_count: DEFAULT_WEEK_COUNT,
            excluded_directories: vec![],
        }
    }

    fn git_email() -> Option<String> {
        let output = Command::new("git")
            .args(["config", "--get", "user.email"])
            .output()
            .ok()?;

        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
    }
}

#[derive(Debug)]
pub enum ConfigError {
    NoConfigDirectory,
    Unreadable(std::io::Error),
    Unwritable(std::io::Error),
    Malformed(String),
    NoContributor,
    MissingWorkspace(String),
    WeekCountOutOfRange(usize),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoConfigDirectory => write!(
                formatter,
                "There is no configuration directory on this system"
            ),
            Self::Unreadable(failure) => {
                write!(formatter, "Cannot read the configuration file: {failure}")
            }
            Self::Unwritable(failure) => {
                write!(formatter, "Cannot create the configuration file: {failure}")
            }
            Self::Malformed(detail) => {
                write!(formatter, "Cannot parse the configuration: {detail}")
            }
            Self::NoContributor => write!(
                formatter,
                "There is no contributor in the configuration: set the email to look for"
            ),
            Self::MissingWorkspace(path) => write!(
                formatter,
                "There is no directory \"{path}\" to look for repositories in"
            ),
            Self::WeekCountOutOfRange(given) => write!(
                formatter,
                "Cannot show {given} weeks: week_count goes from 1 to {MAX_WEEK_COUNT}"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::Configuration;

    const MINIMAL: &str = r#"
        workspace = "."
        contributor = "jane@example.com"
    "#;

    fn configuration(content: &str) -> Configuration {
        Configuration::from_toml(content).expect("configuration lisible")
    }

    fn refusal_of(configuration: Configuration) -> String {
        configuration
            .verified()
            .expect_err("configuration refusée")
            .to_string()
    }

    #[test]
    fn it_should_fall_back_on_defaults() {
        let read = configuration(MINIMAL);

        assert_eq!(12, read.default_week_count());
        assert!(read.workspace().excludes("node_modules"));
        assert!(!read.workspace().excludes("archive"));
    }

    #[test]
    fn it_should_exclude_the_chosen_directories_on_top_of_dependencies() {
        let read = configuration(&format!("{MINIMAL}\nexcluded_directories = ['archive']"));

        assert!(read.workspace().excludes("archive"));
        assert!(read.workspace().excludes("vendor"));
    }

    #[test]
    fn it_should_refuse_a_file_without_workspace() {
        assert!(Configuration::from_toml("contributor = 'jane@example.com'").is_err());
    }

    #[test]
    fn it_should_read_back_what_it_writes() {
        let written = configuration(&format!(
            "{MINIMAL}\nweek_count = 4\nexcluded_directories = ['archive']"
        ));

        assert_eq!(
            written,
            configuration(&written.to_toml().expect("sérialisation possible")),
        );
    }

    #[test]
    fn it_should_accept_a_usable_configuration() {
        for week_count in [1, 52] {
            let usable = configuration(&format!("{MINIMAL}\nweek_count = {week_count}"));

            assert!(usable.verified().is_ok());
        }
    }

    #[test]
    fn it_should_refuse_an_unusable_configuration() {
        assert_eq!(
            "There is no contributor in the configuration: set the email to look for",
            refusal_of(configuration("workspace = '.'\ncontributor = '  '")),
        );
        assert_eq!(
            "There is no directory \"~/workspace\" to look for repositories in",
            refusal_of(configuration(
                "workspace = '~/workspace'\ncontributor = 'jane@example.com'"
            )),
        );

        for week_count in [0, 53] {
            assert_eq!(
                format!("Cannot show {week_count} weeks: week_count goes from 1 to 52"),
                refusal_of(configuration(&format!(
                    "{MINIMAL}\nweek_count = {week_count}"
                ))),
            );
        }
    }
}
