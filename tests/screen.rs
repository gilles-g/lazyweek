mod common;

use common::{app_reading, commit, friday, press, reference_commits, week};
use insta::assert_snapshot;
use lazyweek::app::App;
use lazyweek::command::Command;
use lazyweek::ui::{self, Palette};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Modifier;

const CONTEXT: &str = "jane@example.com · /home/jane/workspace";

fn draw(app: &mut App, width: u16, height: u16, palette: Palette) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal de test");
    terminal
        .draw(|frame| ui::render(frame, app, CONTEXT, palette))
        .expect("le rendu aboutit");

    terminal
}

fn screen(app: &mut App, width: u16, height: u16) -> Terminal<TestBackend> {
    draw(app, width, height, Palette::Colored)
}

fn modifiers_at(buffer: &Buffer, x: u16, y: u16) -> Modifier {
    buffer[(x, y)].modifier
}

#[test]
fn it_should_show_the_grid_above_the_opened_week() {
    let mut app = app_reading(&reference_commits(), 4);
    press(
        &mut app,
        &[
            Command::Open,
            Command::Down,
            Command::Down,
            Command::Open,
            Command::Back,
        ],
    );

    assert_snapshot!(screen(&mut app, 80, 26).backend());
}

#[test]
fn it_should_only_detail_the_selected_depot() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Down, Command::Open]);

    assert_snapshot!(screen(&mut app, 80, 26).backend());
}

#[test]
fn it_should_say_that_the_first_reading_is_under_way() {
    let mut app = App::new(friday(), 4, week("2026-W31"));

    assert_snapshot!(screen(&mut app, 60, 15).backend());
}

#[test]
fn it_should_say_that_nothing_happened() {
    let mut app = app_reading(&[], 4);

    assert_snapshot!(screen(&mut app, 60, 15).backend());
}

#[test]
fn it_should_ask_for_a_larger_terminal() {
    let mut app = app_reading(&reference_commits(), 4);

    assert_snapshot!(screen(&mut app, 40, 5).backend());
}

#[test]
fn it_should_open_the_help_over_the_activity() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Help]);

    assert_snapshot!(screen(&mut app, 80, 26).backend());
}

#[test]
fn it_should_say_what_a_narrow_terminal_hides() {
    let commits: Vec<_> = (0..12)
        .map(|rank| {
            commit(
                &format!("github/une-organisation/depot-numero-{rank:02}"),
                "2026-07-31 10:00",
                "fix",
            )
        })
        .collect();
    let mut app = app_reading(&commits, 52);
    press(&mut app, &[Command::Down; 7]);
    press(&mut app, &[Command::OlderWeek; 12]);

    assert_snapshot!(screen(&mut app, 60, 20).backend());
}

#[test]
fn it_should_keep_the_current_week_next_to_the_depot_names() {
    let mut app = app_reading(&reference_commits(), 52);
    let terminal = screen(&mut app, 60, 15);

    assert!(
        terminal
            .backend()
            .to_string()
            .contains("│             W31 W30 W29")
    );
}

#[test]
fn it_should_keep_the_refresh_witness_visible_on_a_narrow_terminal() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::Refresh]);
    let terminal = screen(&mut app, 60, 15);

    assert!(
        terminal
            .backend()
            .to_string()
            .contains("4 weeks · refreshing… \"")
    );
}

#[test]
fn it_should_never_let_an_escape_sequence_through() {
    let mut app = app_reading(
        &[commit(
            "boutique",
            "2026-07-31 10:00",
            "fix: \u{1b}[31mrouge\u{7}",
        )],
        4,
    );
    press(&mut app, &[Command::Open, Command::Open]);
    let terminal = screen(&mut app, 80, 26);

    assert!(terminal.backend().to_string().contains("fix: [31mrouge"));
    assert!(
        terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .all(|cell| !cell.symbol().contains(char::is_control))
    );
}

#[test]
fn it_should_only_mark_the_opened_week_in_the_header() {
    let mut app = app_reading(&reference_commits(), 4);
    press(&mut app, &[Command::OlderWeek]);
    let terminal = screen(&mut app, 80, 26);
    let buffer = terminal.backend().buffer();

    assert!(!modifiers_at(buffer, 14, 2).contains(Modifier::REVERSED));
    assert!(modifiers_at(buffer, 18, 2).contains(Modifier::REVERSED));
    assert!(!modifiers_at(buffer, 20, 4).contains(Modifier::REVERSED));
}

#[test]
fn it_should_tell_levels_apart_without_colors() {
    let mut app = app_reading(&reference_commits(), 4);
    let terminal = draw(&mut app, 80, 26, Palette::Monochrome);
    let buffer = terminal.backend().buffer();

    assert_eq!(Modifier::REVERSED, modifiers_at(buffer, 16, 4));
    assert_eq!(Modifier::DIM, modifiers_at(buffer, 16, 5));
}
