const TOUJOURS_ECARTES: [&str; 4] = ["vendor", "node_modules", ".idea", "var"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DossiersExclus {
    names: Vec<String>,
}

impl DossiersExclus {
    pub fn new(chosen: impl IntoIterator<Item = impl Into<String>>) -> Self {
        let mut names: Vec<String> = TOUJOURS_ECARTES
            .iter()
            .map(|always| (*always).to_owned())
            .collect();

        for name in chosen {
            let name = name.into().trim().to_owned();

            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }

        Self { names }
    }

    pub fn excludes(&self, directory_name: &str) -> bool {
        self.names.iter().any(|excluded| excluded == directory_name)
    }
}

impl Default for DossiersExclus {
    fn default() -> Self {
        Self::new(Vec::<String>::new())
    }
}

#[cfg(test)]
mod tests {
    use super::DossiersExclus;

    #[test]
    fn it_should_exclude_a_chosen_name() {
        assert!(DossiersExclus::new(["archive"]).excludes("archive"));
    }

    #[test]
    fn it_should_exclude_the_depots_of_dependencies_even_without_a_choice() {
        let exclus = DossiersExclus::default();

        assert!(exclus.excludes("vendor"));
        assert!(exclus.excludes("node_modules"));
    }

    #[test]
    fn it_should_keep_excluding_dependencies_when_a_choice_is_made() {
        let exclus = DossiersExclus::new(["archive"]);

        assert!(
            exclus.excludes("vendor"),
            "un choix de l'utilisateur s'ajoute à la règle, il ne la remplace pas",
        );
    }

    #[test]
    fn it_should_let_any_other_name_through() {
        assert!(!DossiersExclus::new(["archive"]).excludes("gitlab"));
    }

    #[test]
    fn it_should_survive_a_sloppy_configuration() {
        let exclus = DossiersExclus::new([" archive ", "", "vendor"]);

        assert!(
            exclus.excludes("archive"),
            "les espaces autour sont du bruit"
        );
        assert!(!exclus.excludes(""), "une entrée vide n'écarte rien");
    }
}
