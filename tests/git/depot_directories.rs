use std::path::Path;

use lazyweek::domain::{DossiersExclus, EspaceDeTravail};
use lazyweek::git::DepotDirectories;
use tempfile::TempDir;

fn workspace_with(depots: &[&str]) -> TempDir {
    let root = TempDir::new().expect("dossier temporaire créable");

    for depot in depots {
        std::fs::create_dir_all(root.path().join(depot).join(".git"))
            .expect("arborescence créable");
    }

    root
}

fn found_under(root: &Path) -> Vec<String> {
    found_under_excluding(root, Vec::<String>::new())
}

fn found_under_excluding(
    root: &Path,
    excluded: impl IntoIterator<Item = impl Into<String>>,
) -> Vec<String> {
    let base = root.to_string_lossy().into_owned();
    let workspace = EspaceDeTravail::new(base, DossiersExclus::new(excluded));

    DepotDirectories::new()
        .find_under(&workspace)
        .into_iter()
        .map(|path| {
            Path::new(&path)
                .strip_prefix(root)
                .expect("dépôt situé sous la racine")
                .components()
                .map(|component| component.as_os_str().to_string_lossy())
                .collect::<Vec<_>>()
                .join("/")
        })
        .collect()
}

#[test]
fn it_should_find_a_depot_at_each_accepted_depth() {
    let root = workspace_with(&["boutique", "gitlab/planning", "github/gilles-g/dev-gourou"]);

    assert_eq!(
        vec!["boutique", "github/gilles-g/dev-gourou", "gitlab/planning"],
        found_under(root.path()),
        "les chemins sont triés, ce qui départage deux dépôts d'égale activité",
    );
}

#[test]
fn it_should_ignore_a_depot_buried_too_deep() {
    let root = workspace_with(&["un/deux/trois/quatre"]);

    assert!(
        found_under(root.path()).is_empty(),
        "au-delà de trois niveaux, ce n'est plus un dépôt de l'espace de travail",
    );
}

#[test]
fn it_should_ignore_the_depots_of_dependencies() {
    let root = workspace_with(&[
        "projet",
        "projet/vendor/paquet",
        "projet/node_modules/paquet",
        "projet/var/cache",
        "projet/.idea/greffon",
    ]);

    assert_eq!(
        vec!["projet"],
        found_under(root.path()),
        "un dépôt embarqué par une dépendance ne raconte pas notre travail",
    );
}

#[test]
fn it_should_ignore_the_depots_of_a_directory_the_user_excluded() {
    let root = workspace_with(&["en-cours", "archive/vieux-projet", "gitlab/archive/ancien"]);

    assert_eq!(
        vec!["en-cours"],
        found_under_excluding(root.path(), ["archive"]),
        "un nom exclu l'est à n'importe quelle profondeur",
    );
}

#[test]
fn it_should_still_find_the_depots_the_user_kept() {
    let root = workspace_with(&["gitlab/planning", "archive/vieux-projet"]);

    assert_eq!(
        vec!["archive/vieux-projet", "gitlab/planning"],
        found_under_excluding(root.path(), ["sandbox"]),
        "exclure un nom absent de l'espace de travail ne retire rien",
    );
}

#[test]
fn it_should_explore_a_root_whose_own_name_is_excluded() {
    let root = workspace_with(&["projet"]);
    let name = root
        .path()
        .file_name()
        .expect("le dossier temporaire a un nom")
        .to_string_lossy()
        .into_owned();

    assert_eq!(
        vec!["projet"],
        found_under_excluding(root.path(), [name]),
        "la racine est celle que l'utilisateur a désignée, on y descend quand même",
    );
}

#[test]
fn it_should_still_find_depots_when_git_itself_is_excluded() {
    let root = workspace_with(&["projet"]);

    assert_eq!(vec!["projet"], found_under_excluding(root.path(), [".git"]));
}

#[test]
fn it_should_not_count_a_worktree_as_another_depot() {
    let root = workspace_with(&["projet"]);
    let worktree = root.path().join("projet-correctif");
    std::fs::create_dir(&worktree).expect("dossier créable");
    std::fs::write(worktree.join(".git"), "gitdir: ../projet/.git/worktrees/x")
        .expect("fichier créable");

    assert_eq!(vec!["projet"], found_under(root.path()));
}

#[test]
fn it_should_return_nothing_when_the_root_does_not_exist() {
    assert_eq!(
        Vec::<String>::new(),
        found_under(Path::new("/chemin/qui/nexiste/pas"))
    );
}

#[test]
fn it_should_return_nothing_when_no_depot_is_there() {
    let root = TempDir::new().expect("dossier temporaire créable");
    std::fs::create_dir_all(root.path().join("juste-un-dossier")).expect("dossier créable");

    assert_eq!(Vec::<String>::new(), found_under(root.path()));
}
