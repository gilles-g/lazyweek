use chrono::{DateTime, FixedOffset, NaiveDate};
use lazyweek::domain::{
    ActiviteDuContributeur, Commit, Depot, MessageDeCommit, NiveauDIntensite, Periode,
    SemaineDActivite, SemaineIso,
};

fn day(date: &str) -> NaiveDate {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("date de test lisible")
}

fn week(year: i32, number: u32) -> SemaineIso {
    SemaineIso::from_year_and_week(year, number).expect("semaine ISO existante")
}

fn commit(depot: &str, moment: &str, message: &str) -> Commit {
    let created_at =
        DateTime::<FixedOffset>::parse_from_str(&format!("{moment} +0200"), "%Y-%m-%d %H:%M %z")
            .expect("horodatage de test lisible");

    Commit::new(
        "0123456789abcdef",
        created_at,
        MessageDeCommit::new(message),
        Depot::new(depot, format!("/tmp/{depot}")),
    )
}

fn reference_commits() -> Vec<Commit> {
    vec![
        commit(
            "boutique",
            "2026-07-31 10:00",
            "feat(panier): recherche doublon prospect - SHOP-1715",
        ),
        commit(
            "boutique",
            "2026-07-30 09:00",
            "feat(panier): recherche doublon prospect - SHOP-1715",
        ),
        commit("boutique", "2026-07-29 09:00", "fix"),
        commit("vitrine", "2026-07-28 09:00", "Refonte page contact"),
        commit(
            "boutique",
            "2026-07-22 09:00",
            "chore(gestion): mise à jour dépendances",
        ),
    ]
}

fn last_two_weeks() -> Periode {
    Periode::last_weeks(day("2026-07-31"), 2).expect("période de deux semaines")
}

fn reference_activite() -> ActiviteDuContributeur {
    ActiviteDuContributeur::from_commits(&reference_commits(), &last_two_weeks())
}

#[test]
fn it_should_group_commits_by_week_then_by_depot() {
    let activite = reference_activite();

    assert_eq!(2, activite.weeks().len());
    assert_eq!(5, activite.commit_count());

    let week = activite
        .week_of(week(2026, 31))
        .expect("semaine 31 couverte");

    assert_eq!(4, week.commit_count());
    assert_eq!(2, week.touched_depot_count());
    assert_eq!("boutique", week.activities()[0].depot().name());
}

#[test]
fn it_should_merge_commits_of_the_same_ticket_into_one_chantier() {
    let activite = reference_activite();
    let week = activite
        .week_of(week(2026, 31))
        .expect("semaine 31 couverte");
    let chantiers = week.activities()[0].chantiers();

    assert_eq!(2, chantiers.len());
    assert_eq!("SHOP-1715", chantiers.first().reference());
    assert_eq!(2, chantiers.first().commit_count());
    assert_eq!("Recherche doublon prospect", chantiers.first().label());
}

#[test]
fn it_should_break_the_week_down_into_seven_named_days() {
    let activite = reference_activite();
    let days = activite
        .week_of(week(2026, 31))
        .expect("semaine 31 couverte")
        .daily_breakdown();

    assert_eq!(7, days.len());
    assert_eq!("Mon 27 Jul", days[0].label());
    assert!(days[0].is_empty());
    assert_eq!("vitrine", days[1].activities()[0].depot().name());
    assert_eq!(1, days[4].commit_count());
    assert!(days[6].is_empty());
}

#[test]
fn it_should_keep_a_week_without_commit() {
    let period = Periode::last_weeks(day("2026-07-31"), 3).expect("trois semaines");
    let activite = ActiviteDuContributeur::from_commits(
        &[commit("boutique", "2026-07-31 10:00", "fix")],
        &period,
    );

    let commit_counts: Vec<usize> = activite
        .weeks()
        .iter()
        .map(SemaineDActivite::commit_count)
        .collect();

    assert_eq!(vec![1, 0, 0], commit_counts);
}

#[test]
fn it_should_ignore_commits_outside_the_period() {
    let period = Periode::last_weeks(day("2026-07-31"), 1).expect("une semaine");
    let activite = ActiviteDuContributeur::from_commits(
        &[
            commit("boutique", "2026-07-31 10:00", "fix"),
            commit("boutique", "2026-01-05 10:00", "feat: vieux travail"),
        ],
        &period,
    );

    assert_eq!(1, activite.commit_count());
}

#[test]
fn it_should_cross_depots_and_weeks_in_the_grid() {
    let grid = reference_activite().grid();

    assert_eq!(
        vec!["boutique", "vitrine"],
        grid.depots().iter().map(Depot::name).collect::<Vec<_>>(),
    );
    assert_eq!(2, grid.weeks().len());

    let boutique = Depot::new("boutique", "/tmp/boutique");
    let vitrine = Depot::new("vitrine", "/tmp/vitrine");
    let week31 = week(2026, 31);

    assert_eq!(3, grid.commit_count(&boutique, week31));
    assert_eq!(1, grid.commit_count(&vitrine, week31));
    assert_eq!(0, grid.commit_count(&vitrine, week(2026, 30)));
    assert_eq!(3, grid.maximum());
    assert_eq!(4, grid.week_total(week31));
}

#[test]
fn it_should_measure_intensity_against_the_busiest_cell() {
    let grid = reference_activite().grid();
    let week31 = week(2026, 31);

    assert_eq!(
        NiveauDIntensite::High,
        grid.intensity(&Depot::new("boutique", "/tmp/boutique"), week31)
            .level(),
    );
    assert_eq!(
        NiveauDIntensite::Low,
        grid.intensity(&Depot::new("vitrine", "/tmp/vitrine"), week31)
            .level(),
    );
    assert_eq!(
        NiveauDIntensite::None,
        grid.intensity(&Depot::new("vitrine", "/tmp/vitrine"), week(2026, 30))
            .level(),
    );
}

#[test]
fn it_should_refuse_a_week_outside_the_period() {
    let activite = ActiviteDuContributeur::from_commits(&[], &last_two_weeks());

    assert!(activite.week_of(week(2020, 1)).is_err());
}
