mod detail;
mod grid;
mod help;
mod palette;

pub use palette::Palette;

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Paragraph, Wrap};

use crate::app::App;
use crate::labels::{counted, cut_right};

const MIN_WIDTH: u16 = 60;

const MIN_HEIGHT: u16 = 15;

const READING: &str = "Reading repos…";

const SHORTCUTS: &str = " ← newer  → older  ↑↓ repo  Enter open  +/- range  r refresh";

pub fn render(frame: &mut Frame, app: &mut App, context: &str, palette: Palette) {
    let area = frame.area();

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let message = format!("Enlarge the terminal: at least {MIN_WIDTH} × {MIN_HEIGHT}.");

        frame.render_widget(Paragraph::new(message).wrap(Wrap { trim: true }), area);

        return;
    }

    let [header, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let grid_height = grid::wanted_height(app).min(area.height / 2);
    let [grid_area, detail_area] =
        Layout::vertical([Constraint::Length(grid_height), Constraint::Fill(1)]).areas(body);

    render_header(frame, app, context, palette, header);
    grid::render(frame, app, palette, grid_area);
    detail::render(frame, app, palette, detail_area);
    render_footer(frame, palette, footer);

    if app.is_help_open() {
        help::render(frame, palette, area);
    }
}

fn render_header(frame: &mut Frame, app: &App, context: &str, palette: Palette, area: Rect) {
    let mut pinned = Line::from(format!("  {} ", counted(app.depth(), "week")));

    if app.is_reading() && app.activite().is_some() {
        pinned.push_span(Span::styled("· refreshing… ", palette.accent()));
    }

    render_bar(
        frame,
        &Line::raw(format!(" lazyweek · {context}")),
        pinned,
        area,
    );
}

fn render_footer(frame: &mut Frame, palette: Palette, area: Rect) {
    render_bar(
        frame,
        &Line::styled(SHORTCUTS, palette.muted()),
        Line::styled("  ? help ", palette.accent()),
        area,
    );
}

fn render_bar(frame: &mut Frame, text: &Line, pinned: Line, area: Rect) {
    let room = usize::from(area.width).saturating_sub(pinned.width());

    frame.render_widget(
        Line::styled(cut_right(&text.to_string(), room), text.style),
        area,
    );
    frame.render_widget(pinned.right_aligned(), area);
}
