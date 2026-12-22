use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};

use super::Palette;

const SHORTCUTS: [(&str, &str); 12] = [
    ("← →", "newer / older week"),
    ("t", "current week"),
    ("↑ ↓", "choose a repo: the detail follows"),
    ("Enter", "go to the detail, unfold the commits"),
    ("Tab", "switch between grid and detail"),
    ("PgUp PgDn", "scroll the detail"),
    ("+ -", "more / fewer weeks"),
    ("r", "read the repos again"),
    ("Esc", "back to the grid, then to all repos"),
    ("?", "open or close this help"),
    ("q  Ctrl+C", "quit"),
    ("h j k l", "same as ← ↓ ↑ →"),
];

const WIDTH: u16 = 56;

const HEIGHT: u16 = 14;

pub fn render(frame: &mut Frame, palette: Palette, area: Rect) {
    let area = area.centered(Constraint::Length(WIDTH), Constraint::Length(HEIGHT));
    let lines: Vec<Line> = SHORTCUTS
        .iter()
        .map(|(keys, effect)| {
            Line::from(vec![
                Span::styled(format!(" {keys:<14} "), palette.accent()),
                Span::raw(*effect),
            ])
        })
        .collect();

    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(" Help ")
                .border_style(palette.accent()),
        ),
        area,
    );
}
