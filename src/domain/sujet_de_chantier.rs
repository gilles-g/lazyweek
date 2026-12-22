#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SujetDeChantier {
    key: String,
    label: String,
}

impl SujetDeChantier {
    pub fn new(key: String, label: String) -> Self {
        Self { key, label }
    }

    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn label(&self) -> &str {
        &self.label
    }
}
