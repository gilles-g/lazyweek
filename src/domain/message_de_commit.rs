use std::sync::LazyLock;

use regex::Regex;

use super::{NatureDuTravail, ReferenceTicket, SujetDeChantier};

static CONVENTIONAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?<prefix>[a-zA-Z]+)(?:\((?<scope>[^)]+)\))?!?:\s*(?<description>.+)$")
        .expect("le motif de commit conventionnel est valide")
});

const TRAILING_SEPARATORS: [char; 9] = [' ', '\t', '\n', '-', '–', '—', ':', '·', '|'];

const WITHOUT_LABEL: &str = "Untitled";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageDeCommit {
    subject: String,
    prefix: String,
    scope: String,
    description: String,
}

impl MessageDeCommit {
    pub fn new(value: &str) -> Self {
        let subject = value
            .trim()
            .lines()
            .next()
            .unwrap_or_default()
            .trim()
            .to_owned();

        let found = CONVENTIONAL.captures(&subject);
        let part = |name: &str| {
            found
                .as_ref()
                .and_then(|captures| captures.name(name))
                .map_or_else(String::new, |group| group.as_str().trim().to_owned())
        };

        let description = part("description");

        Self {
            prefix: part("prefix"),
            scope: part("scope").to_lowercase(),
            description: if description.is_empty() {
                subject.clone()
            } else {
                description
            },
            subject,
        }
    }

    pub fn subject(&self) -> &str {
        &self.subject
    }

    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    pub fn scope(&self) -> &str {
        &self.scope
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn nature(&self) -> NatureDuTravail {
        NatureDuTravail::from_prefix(&self.prefix)
    }

    pub fn chantier_subject(&self) -> SujetDeChantier {
        let description = self.description.trim();

        if let Some(reference) = ReferenceTicket::from_message(&self.subject) {
            return SujetDeChantier::new(
                reference.value().to_owned(),
                Self::readable(&description.replace(reference.value(), "")),
            );
        }

        let key = if self.scope.is_empty() {
            description.to_lowercase()
        } else {
            format!("{}:{}", self.scope, description.to_lowercase())
        };

        SujetDeChantier::new(key, Self::readable(description))
    }

    fn readable(description: &str) -> String {
        let clean = description.trim_matches(|character| TRAILING_SEPARATORS.contains(&character));

        if clean.is_empty() {
            return WITHOUT_LABEL.to_owned();
        }

        Self::capitalize_first_word(clean)
    }

    fn capitalize_first_word(value: &str) -> String {
        let Some((offset, first)) = value
            .char_indices()
            .find(|(_, character)| character.is_alphanumeric())
        else {
            return value.to_owned();
        };

        let mut capitalized = String::with_capacity(value.len());
        capitalized.push_str(&value[..offset]);
        capitalized.extend(first.to_uppercase());
        capitalized.push_str(&value[offset + first.len_utf8()..]);

        capitalized
    }
}
