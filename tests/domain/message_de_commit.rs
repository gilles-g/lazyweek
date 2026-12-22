use lazyweek::domain::{MessageDeCommit, NatureDuTravail};

#[test]
fn it_should_split_a_conventional_commit() {
    let message = MessageDeCommit::new("feat(panier): recherche doublon prospect - SHOP-1715");

    assert_eq!("feat", message.prefix());
    assert_eq!("panier", message.scope());
    assert_eq!(
        "recherche doublon prospect - SHOP-1715",
        message.description()
    );
}

#[test]
fn it_should_keep_a_free_message_as_its_own_description() {
    let message = MessageDeCommit::new("fix");

    assert_eq!("", message.prefix());
    assert_eq!("", message.scope());
    assert_eq!("fix", message.description());
}

#[test]
fn it_should_only_keep_the_first_line() {
    let message =
        MessageDeCommit::new("feat(gestion): ajout menu collapse\n\nDétail sur plusieurs lignes.");

    assert_eq!("feat(gestion): ajout menu collapse", message.subject());
    assert_eq!("ajout menu collapse", message.description());
}

#[test]
fn it_should_deduce_the_nature_of_work() {
    let cases = [
        (
            "feat",
            "feat(panier): création prospect",
            NatureDuTravail::Feature,
        ),
        (
            "hotfix",
            "hotfix(gestion): changement titre virement bancaire",
            NatureDuTravail::Fix,
        ),
        (
            "chore",
            "chore(gestion): mise à jour dépendances",
            NatureDuTravail::Maintenance,
        ),
        (
            "refactor",
            "refactor: extraction du calcul",
            NatureDuTravail::Refactoring,
        ),
        (
            "docs",
            "docs: mise à jour du readme",
            NatureDuTravail::Documentation,
        ),
        ("sans préfixe", "fix", NatureDuTravail::Other),
    ];

    for (label, subject, expected) in cases {
        assert_eq!(expected, MessageDeCommit::new(subject).nature(), "{label}");
    }
}

#[test]
fn it_should_use_the_ticket_reference_as_chantier_key() {
    let subject = MessageDeCommit::new("feat(panier): recherche doublon prospect - SHOP-1715")
        .chantier_subject();

    assert_eq!("SHOP-1715", subject.key());
    assert_eq!("Recherche doublon prospect", subject.label());
}

#[test]
fn it_should_group_two_commits_of_the_same_ticket() {
    let first = MessageDeCommit::new("feat(panier): recherche doublon prospect - SHOP-1715")
        .chantier_subject();
    let second =
        MessageDeCommit::new("fix(panier): SHOP-1715 correction du doublon").chantier_subject();

    assert_eq!(first.key(), second.key());
}

#[test]
fn it_should_distinguish_chantiers_by_scope_and_description() {
    let menu = MessageDeCommit::new("chore(gestion): ajout menu collapse").chantier_subject();
    let cookie = MessageDeCommit::new("chore(gestion): persistance cookie").chantier_subject();

    assert_eq!("gestion:ajout menu collapse", menu.key());
    assert_ne!(menu.key(), cookie.key());
}

#[test]
fn it_should_group_bare_fix_commits_together() {
    let first = MessageDeCommit::new("fix").chantier_subject();
    let second = MessageDeCommit::new("Fix").chantier_subject();

    assert_eq!(first.key(), second.key());
    assert_eq!("Fix", first.label());
}

#[test]
fn it_should_capitalize_an_accented_description() {
    let subject = MessageDeCommit::new("feat: élargissement du filtre").chantier_subject();

    assert_eq!("Élargissement du filtre", subject.label());
}

#[test]
fn it_should_fall_back_when_only_a_reference_remains() {
    let subject = MessageDeCommit::new("fix: SHOP-1715").chantier_subject();

    assert_eq!("SHOP-1715", subject.key());
    assert_eq!("Untitled", subject.label());
}
