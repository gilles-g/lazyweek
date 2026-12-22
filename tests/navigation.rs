mod common;

use common::{
    activite_of, answer, app_reading, commit, day, last_weeks, press, reference_commits, week,
};
use lazyweek::app::{App, Card, Panel};
use lazyweek::command::Command;
use lazyweek::domain::{Depot, Periode};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

fn card(date: &str, depot: &str) -> Card {
    Card {
        day: day(date),
        depot: depot.to_owned(),
    }
}

#[test]
fn it_should_go_back_in_time_to_the_right_as_the_grid_does() {
    let left = KeyEvent::new(KeyCode::Left, KeyModifiers::NONE);
    let right = KeyEvent::new(KeyCode::Right, KeyModifiers::NONE);

    assert_eq!(Some(Command::NewerWeek), Command::from_key(left));
    assert_eq!(Some(Command::OlderWeek), Command::from_key(right));
}

#[test]
fn it_should_only_quit_on_control_c() {
    let control = |key| KeyEvent::new(KeyCode::Char(key), KeyModifiers::CONTROL);

    assert_eq!(Some(Command::Quit), Command::from_key(control('c')));
    assert_eq!(None, Command::from_key(control('r')));
}

#[test]
fn it_should_not_go_beyond_the_current_week() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::NewerWeek]);

    assert_eq!(week("2026-W31"), app.opened());
}

#[test]
fn it_should_open_a_week_of_the_grid_without_reading_again() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::OlderWeek]);

    assert_eq!(None, app.take_request());
    assert_eq!(1, app.opened_week().expect("semaine lue").commit_count());
}

#[test]
fn it_should_read_a_week_older_than_the_grid() {
    let mut commits = reference_commits();
    commits.push(commit("boutique", "2026-07-01 09:00", "fix: ancien"));
    let mut app = app_reading(&commits, 4);

    press(&mut app, &[Command::OlderWeek; 4]);

    assert_eq!(week("2026-W27"), app.opened());
    assert!(app.opened_week().is_none());
    assert_eq!(
        Some(vec![Periode::for_week(week("2026-W27"))]),
        app.take_request(),
    );

    app.receive(activite_of(&commits, &Periode::for_week(week("2026-W27"))));

    assert_eq!(1, app.opened_week().expect("semaine lue").commit_count());
    assert_eq!(
        4,
        app.activite()
            .expect("grille intacte")
            .period()
            .week_count()
    );
}

#[test]
fn it_should_come_back_to_the_current_week() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::OlderWeek; 3]);
    press(&mut app, &[Command::CurrentWeek]);

    assert_eq!(week("2026-W31"), app.opened());
}

#[test]
fn it_should_walk_through_the_offered_depths() {
    let mut app = app_reading(&[], 10);

    press(&mut app, &[Command::Deeper]);
    assert_eq!(12, app.depth());

    press(&mut app, &[Command::Deeper; 5]);
    assert_eq!(52, app.depth());

    press(&mut app, &[Command::Shallower; 9]);
    assert_eq!(4, app.depth());
}

#[test]
fn it_should_only_ask_for_the_last_depth_chosen() {
    let mut app = app_reading(&[], 4);
    press(&mut app, &[Command::Deeper, Command::Deeper]);

    assert_eq!(Some(vec![last_weeks(12)]), app.take_request());
}

#[test]
fn it_should_ignore_a_reading_that_is_no_longer_wanted() {
    let mut app = app_reading(&[], 4);
    press(&mut app, &[Command::Deeper, Command::Deeper]);

    app.receive(activite_of(&[], &last_weeks(8)));
    assert_eq!(&last_weeks(4), app.activite().expect("grille").period());
    assert!(app.is_reading());

    app.receive(activite_of(&[], &last_weeks(12)));
    assert_eq!(&last_weeks(12), app.activite().expect("grille").period());
    assert!(!app.is_reading());
}

#[test]
fn it_should_keep_showing_the_activity_while_refreshing() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Refresh]);

    assert!(app.is_reading());
    assert_eq!(5, app.activite().expect("grille").commit_count());

    let mut commits = reference_commits();
    commits.push(commit("vitrine", "2026-07-31 11:00", "fix: nouveau"));
    answer(&mut app, &commits);

    assert_eq!(6, app.activite().expect("grille").commit_count());
    assert_eq!(5, app.opened_week().expect("semaine").commit_count());
}

#[test]
fn it_should_keep_the_freshest_of_two_refreshes() {
    let mut app = app_reading(&[], 4);
    press(&mut app, &[Command::Refresh]);
    assert!(app.take_request().is_some());
    press(&mut app, &[Command::Refresh]);
    assert!(app.take_request().is_some());

    app.receive(activite_of(&[], &last_weeks(4)));
    app.receive(activite_of(&reference_commits(), &last_weeks(4)));

    assert_eq!(5, app.activite().expect("grille").commit_count());
}

#[test]
fn it_should_read_an_older_week_again_after_leaving_it() {
    let mut app = app_reading(&[], 4);
    press(&mut app, &[Command::OlderWeek; 4]);
    answer(&mut app, &[]);
    press(
        &mut app,
        &[Command::CurrentWeek, Command::Refresh, Command::OlderWeek],
    );
    answer(&mut app, &[]);
    press(&mut app, &[Command::OlderWeek; 3]);

    assert!(app.opened_week().is_none());
    assert!(app.take_request().is_some());
}

#[test]
fn it_should_follow_the_calendar_when_left_open_over_a_weekend() {
    let mut app = app_reading(&reference_commits(), 4);
    let next_monday = day("2026-08-03");

    app.obey(Command::NewerWeek, next_monday);

    assert_eq!(week("2026-W32"), app.opened());
    assert_eq!(
        Some(vec![
            Periode::last_weeks(next_monday, 4).expect("quatre semaines")
        ]),
        app.take_request(),
    );
}

fn commit_count_of_the_opened_week(app: &App) -> usize {
    app.opened_week().expect("semaine lue").commit_count()
}

fn selected_depot(app: &App) -> Option<&str> {
    app.selected_depot().map(Depot::name)
}

#[test]
fn it_should_only_show_the_selected_depot() {
    let mut app = app_reading(&reference_commits(), 4);
    assert_eq!(None, selected_depot(&app));
    assert_eq!(4, commit_count_of_the_opened_week(&app));

    press(&mut app, &[Command::Down]);
    assert_eq!(Some("boutique"), selected_depot(&app));
    assert_eq!(3, commit_count_of_the_opened_week(&app));

    press(&mut app, &[Command::Down; 5]);
    assert_eq!(Some("vitrine"), selected_depot(&app));
    assert_eq!(1, commit_count_of_the_opened_week(&app));

    press(&mut app, &[Command::Up; 5]);
    assert_eq!(None, selected_depot(&app));
    assert_eq!(4, commit_count_of_the_opened_week(&app));
}

#[test]
fn it_should_not_open_another_depot_when_the_selected_one_is_idle() {
    let mut app = app_reading(&reference_commits(), 4);
    press(
        &mut app,
        &[
            Command::Down,
            Command::Down,
            Command::OlderWeek,
            Command::Open,
            Command::Open,
        ],
    );

    assert_eq!(0, commit_count_of_the_opened_week(&app));
    assert!(!app.is_unfolded(&card("2026-07-22", "boutique")));
}

#[test]
fn it_should_come_back_to_the_grid_then_to_all_depots() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Down, Command::Open, Command::Back]);

    assert_eq!(Panel::Grid, app.panel());
    assert_eq!(Some("boutique"), selected_depot(&app));

    press(&mut app, &[Command::Back]);
    assert_eq!(None, selected_depot(&app));
}

#[test]
fn it_should_keep_the_selected_depot_when_a_refresh_moves_its_row() {
    let mut commits = reference_commits();
    let mut app = app_reading(&commits, 4);
    press(&mut app, &[Command::Down, Command::Down, Command::Refresh]);

    commits.extend(vec![commit("vitrine", "2026-07-31 11:00", "fix"); 9]);
    answer(&mut app, &commits);

    assert_eq!(Some("vitrine"), selected_depot(&app));
    assert_eq!(10, commit_count_of_the_opened_week(&app));
}

#[test]
fn it_should_show_all_depots_when_the_selected_one_leaves_the_grid() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Down, Command::Down, Command::Refresh]);
    answer(&mut app, &[commit("boutique", "2026-07-31 10:00", "fix")]);

    assert_eq!(None, selected_depot(&app));
    assert_eq!(1, commit_count_of_the_opened_week(&app));
}

#[test]
fn it_should_unfold_then_fold_the_commits_back() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Open, Command::Open]);
    assert_eq!(Panel::Detail, app.panel());
    assert!(app.is_unfolded(&card("2026-07-28", "vitrine")));

    press(&mut app, &[Command::Open]);
    assert!(!app.is_unfolded(&card("2026-07-28", "vitrine")));
}

#[test]
fn it_should_only_listen_to_help_keys_while_help_is_open() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Help, Command::OlderWeek]);

    assert_eq!(week("2026-W31"), app.opened());

    press(&mut app, &[Command::Back]);
    assert!(!app.is_help_open());
    assert!(app.is_running());
}

#[test]
fn it_should_quit_before_anything_was_read() {
    let mut app = App::new(day("2026-07-31"), 4, week("2026-W31"));
    press(&mut app, &[Command::Quit]);

    assert!(!app.is_running());
}
