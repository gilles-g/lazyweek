use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

struct Workspace {
    root: TempDir,
}

impl Workspace {
    fn new() -> Self {
        let workspace = Self {
            root: TempDir::new().expect("dossier temporaire créable"),
        };
        std::fs::create_dir_all(workspace.depot()).expect("dossier créable");
        workspace.git(&["init", "-q"]);
        workspace.configure("jane@example.com", 12);

        workspace
    }

    fn depot(&self) -> PathBuf {
        self.root.path().join("gitlab/planning")
    }

    fn configuration(&self) -> PathBuf {
        self.root.path().join("config.toml")
    }

    fn configure(&self, contributor: &str, week_count: usize) {
        self.write_configuration(&format!(
            "workspace = '{}'\ncontributor = '{contributor}'\nweek_count = {week_count}\n",
            self.root.path().display(),
        ));
    }

    fn write_configuration(&self, content: &str) {
        std::fs::write(self.configuration(), content).expect("fichier créable");
    }

    fn commit(&self, message: &str) {
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
    }

    fn git(&self, arguments: &[&str]) {
        let status = Command::new("git")
            .args(arguments)
            .current_dir(self.depot())
            .env("GIT_CONFIG_GLOBAL", Path::new("/dev/null"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Jane")
            .env("GIT_AUTHOR_EMAIL", "jane@example.com")
            .env("GIT_COMMITTER_NAME", "Jane")
            .env("GIT_COMMITTER_EMAIL", "jane@example.com")
            .status()
            .expect("git est installé");

        assert!(status.success());
    }

    fn run(&self, arguments: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_lazyweek"))
            .args(arguments)
            .env("LAZYWEEK_CONFIG", self.configuration())
            .output()
            .expect("le binaire se lance")
    }

    fn refusal_of(&self, arguments: &[&str]) -> String {
        let output = self.run(arguments);

        assert!(!output.status.success());
        assert!(output.stdout.is_empty());

        String::from_utf8(output.stderr).expect("message lisible")
    }
}

#[test]
fn it_should_print_the_activity_when_the_output_is_not_a_terminal() {
    let workspace = Workspace::new();
    workspace.commit("feat(panier): recherche - SHOP-1715");
    workspace.commit("fix: \u{1b}[31mrouge");

    let output = workspace.run(&["--weeks", "2"]);
    let printed = String::from_utf8(output.stdout).expect("sortie lisible");

    assert!(output.status.success());
    assert!(printed.contains("gitlab/planning     2\n"), "{printed}");
    assert!(printed.contains("SHOP-1715 Recherche · Feature · 1"));
    assert!(printed.contains("fix: [31mrouge"));
    assert!(!printed.contains('\u{1b}'));
}

#[test]
fn it_should_print_a_week_older_than_the_grid() {
    let workspace = Workspace::new();
    workspace.commit("fix");

    let output = workspace.run(&["--weeks", "1", "--week", "2020-W01"]);
    let printed = String::from_utf8(output.stdout).expect("sortie lisible");

    assert!(printed.contains("W01 · Mon 30 Dec → Sun 05 Jan · 0 commits · 0 repos"));
}

#[test]
fn it_should_refuse_an_unusable_configuration_and_name_its_file() {
    let workspace = Workspace::new();

    workspace.configure("", 12);
    let refusal = workspace.refusal_of(&[]);
    assert!(refusal.contains("config.toml: There is no contributor"));

    workspace.configure("jane@example.com", 53);
    assert!(workspace.refusal_of(&[]).contains("Cannot show 53 weeks"));

    workspace.write_configuration("workspace = ");
    let refusal = workspace.refusal_of(&[]);
    assert!(refusal.contains("config.toml: Cannot parse the configuration"));

    workspace.write_configuration("workspace = '~/nulle-part'\ncontributor = 'a@b.c'");
    let refusal = workspace.refusal_of(&[]);
    assert!(refusal.contains("There is no directory \"~/nulle-part\""));
}

#[test]
fn it_should_refuse_impossible_arguments() {
    let workspace = Workspace::new();

    assert!(
        workspace
            .refusal_of(&["--weeks", "0"])
            .contains("from 1 to 52")
    );
    assert!(
        workspace
            .refusal_of(&["--week", "2025-W53"])
            .contains("There is no week matching")
    );
    assert!(
        workspace
            .refusal_of(&["--week", "2999-W01"])
            .contains("it has not started yet")
    );
}
