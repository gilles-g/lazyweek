use std::sync::LazyLock;

use regex::Regex;

static PATTERN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b[A-Z]{2,10}-\d{1,6}\b").expect("le motif de référence de ticket est valide")
});

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReferenceTicket {
    value: String,
}

impl ReferenceTicket {
    pub fn from_message(message: &str) -> Option<Self> {
        PATTERN.find(message).map(|found| Self {
            value: found.as_str().to_owned(),
        })
    }

    pub fn is_present_in(message: &str) -> bool {
        PATTERN.is_match(message)
    }

    pub fn value(&self) -> &str {
        &self.value
    }
}
