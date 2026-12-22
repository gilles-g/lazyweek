use chrono::NaiveDate;
use lazyweek::domain::SemaineIso;

fn day(date: &str) -> NaiveDate {
    NaiveDate::parse_from_str(date, "%Y-%m-%d").expect("date de test lisible")
}

fn week(year: i32, number: u32) -> SemaineIso {
    SemaineIso::from_year_and_week(year, number).expect("semaine ISO existante")
}

#[test]
fn it_should_be_deduced_from_a_date() {
    let week = SemaineIso::from_date(day("2026-07-31"));

    assert_eq!("2026-W31", week.identifier());
    assert_eq!("W31", week.short_label());
}

#[test]
fn it_should_run_from_monday_to_sunday() {
    let week = week(2026, 31);

    assert_eq!(day("2026-07-27"), week.start());
    assert_eq!(day("2026-08-02"), week.end());
}

#[test]
fn it_should_list_its_seven_days() {
    let days = week(2026, 31).days();

    assert_eq!(7, days.len());
    assert_eq!(day("2026-07-27"), days[0]);
    assert_eq!(day("2026-08-02"), days[6]);
}

#[test]
fn it_should_tell_its_first_and_last_days() {
    assert_eq!("Mon 27 Jul → Sun 02 Aug", week(2026, 31).label());
}

#[test]
fn it_should_know_the_previous_week() {
    assert_eq!("2026-W30", week(2026, 31).previous().identifier());
}

#[test]
fn it_should_know_the_next_week() {
    assert_eq!("2026-W32", week(2026, 31).next().identifier());
}

#[test]
fn it_should_cross_the_year_boundary() {
    let first = week(2026, 1);
    let previous = first.previous();

    assert_eq!(2025, previous.year());
    assert_eq!(first.start() - chrono::Days::new(7), previous.start());
}

#[test]
fn it_should_be_read_back_from_its_identifier() {
    let read = SemaineIso::from_identifier("2026-W31").expect("identifiant valide");

    assert_eq!(week(2026, 31), read);
}

#[test]
fn it_should_reject_an_invalid_identifier() {
    assert!(SemaineIso::from_identifier("semaine prochaine").is_err());
}

#[test]
fn it_should_reject_a_week_number_that_does_not_exist() {
    assert!(SemaineIso::from_year_and_week(2025, 53).is_none());
    assert!(SemaineIso::from_year_and_week(2026, 0).is_none());
    assert!(SemaineIso::from_identifier("2025-W53").is_err());

    assert!(
        SemaineIso::from_year_and_week(2026, 53).is_some(),
        "2026 compte 53 semaines ISO",
    );
}

#[test]
fn it_should_tell_whether_it_starts_after_a_date() {
    let friday = day("2026-07-31");

    assert!(week(2026, 32).starts_after(friday));
    assert!(!week(2026, 31).starts_after(friday));
}
