use std::ops::Range;

use crate::domain::{ActiviteDuDepot, Chantier, JourneeDActivite, SemaineDActivite};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::{Palette, READING};
use crate::app::{App, Card, Panel};
use crate::labels::{
    DAY_LABEL_WIDTH, NO_COMMITS, cut_right, line_of_commit, padded, printable, title_of,
    title_of_chantier, title_of_depot, width_of,
};

const TITLE_PADDING: usize = 2;

const CHANTIER_INDENT: usize = 9;

const COMMIT_INDENT: usize = 11;

pub fn render(frame: &mut Frame, app: &mut App, palette: Palette, area: Rect) {
    let is_focused = app.panel() == Panel::Detail;
    let block = Block::bordered().border_style(palette.border(is_focused));
    let inner = block.inner(area);

    let Some(week) = app.opened_week() else {
        let block = block.title(format!(" {} ", app.opened().short_label()));
        frame.render_widget(Paragraph::new(format!(" {READING}")).block(block), area);

        return;
    };

    let title_width = usize::from(inner.width).saturating_sub(TITLE_PADDING);
    let title = app.selected_depot().map_or_else(
        || title_of(&week),
        |depot| title_of_depot(&week, depot, title_width),
    );
    let block = block.title(format!(" {title} "));
    let mut contents = Contents::of(&week, app, palette, inner.width.into());

    app.detail_mut()
        .fit(&contents.cards, contents.lines.len(), inner.height.into());

    if is_focused {
        contents.highlight(app.detail().card(), palette);
    }

    let visible: Vec<Line> = contents
        .lines
        .into_iter()
        .skip(app.detail().offset())
        .take(inner.height.into())
        .collect();

    frame.render_widget(Paragraph::new(visible).block(block), area);
}

struct Contents {
    lines: Vec<Line<'static>>,
    cards: Vec<Range<usize>>,
    card_titles: Vec<usize>,
    width: usize,
}

impl Contents {
    fn of(week: &SemaineDActivite, app: &App, palette: Palette, width: usize) -> Self {
        let mut contents = Self {
            lines: vec![],
            cards: vec![],
            card_titles: vec![],
            width,
        };

        for day in week.daily_breakdown() {
            contents.add_day(&day, app, palette);
        }

        if let Some(first) = contents.cards.first_mut() {
            first.start = 0;
        }

        contents
    }

    fn highlight(&mut self, card: usize, palette: Palette) {
        if let Some(title) = self.card_titles.get(card)
            && let Some(text) = self.lines[*title].spans.last_mut()
        {
            text.style = text.style.patch(palette.selection());
        }
    }

    fn add_day(&mut self, day: &JourneeDActivite, app: &App, palette: Palette) {
        let is_today = day.is_on_day(app.today());
        let style = match (is_today, day.is_empty()) {
            (true, _) => palette.accent(),
            (false, true) => palette.muted(),
            (false, false) => ratatui::style::Style::new(),
        };
        let marker = if is_today { " ● " } else { "   " };
        let label = padded(&day.label(), DAY_LABEL_WIDTH);
        let count = if day.is_empty() {
            NO_COMMITS.to_owned()
        } else {
            day.commit_count().to_string()
        };
        let mut start = self.lines.len();

        self.lines
            .push(Line::styled(format!("{marker}{label}  {count}"), style));

        for activity in day.activities() {
            let card = Card {
                day: day.date(),
                depot: activity.depot().name().to_owned(),
            };

            self.add_activity(activity, app.is_unfolded(&card), palette);
            self.cards.push(start..self.lines.len());
            start = self.lines.len();
        }
    }

    fn add_activity(&mut self, activity: &ActiviteDuDepot, is_unfolded: bool, palette: Palette) {
        let arrow = if is_unfolded { "▾" } else { "▸" };

        self.card_titles.push(self.lines.len());
        self.lines.push(Line::from(vec![
            Span::raw(format!("     {arrow} ")),
            Span::styled(
                format!(
                    "{}  {}",
                    printable(activity.depot().name()),
                    activity.commit_count(),
                ),
                palette.accent(),
            ),
        ]));

        for chantier in activity.chantiers() {
            self.add_chantier(chantier, palette);
        }

        if is_unfolded {
            for commit in activity.commits() {
                let line = line_of_commit(commit);

                self.lines.push(Line::styled(
                    format!(
                        "{}{}",
                        " ".repeat(COMMIT_INDENT),
                        cut_right(&line, self.width.saturating_sub(COMMIT_INDENT)),
                    ),
                    palette.muted(),
                ));
            }
        }
    }

    fn add_chantier(&mut self, chantier: &Chantier, palette: Palette) {
        let summary = format!(
            "{:>16}{:>6} ",
            chantier.dominant_nature().label(),
            chantier.commit_count(),
        );
        let room = self
            .width
            .saturating_sub(CHANTIER_INDENT + width_of(&summary));
        let title = cut_right(&title_of_chantier(chantier), room);

        self.lines.push(Line::from(vec![
            Span::raw(format!(
                "{}{}",
                " ".repeat(CHANTIER_INDENT),
                padded(&title, room),
            )),
            Span::styled(summary, palette.muted()),
        ]));
    }
}
