#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Contributeur {
    email: String,
}

impl Contributeur {
    pub fn from_email(email: &str) -> Self {
        Self {
            email: email.trim().to_owned(),
        }
    }

    pub fn email(&self) -> &str {
        &self.email
    }
}
