use super::DossiersExclus;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Depot {
    name: String,
    path: String,
}

impl Depot {
    pub fn new(name: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            path: path.into(),
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EspaceDeTravail {
    path: String,
    dossiers_exclus: DossiersExclus,
}

impl EspaceDeTravail {
    pub fn new(path: impl Into<String>, dossiers_exclus: DossiersExclus) -> Self {
        Self {
            path: path.into(),
            dossiers_exclus,
        }
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn excludes(&self, directory_name: &str) -> bool {
        self.dossiers_exclus.excludes(directory_name)
    }
}
