use crate::domain::{ActiviteDuContributeur, Depot, GrilleDActivite, SemaineIso};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::{Palette, READING};
use crate::app::{App, Panel};
use crate::labels::{
    CELL_WIDTH, NO_ACTIVITY, TOTAL, blank_when_zero, cells, counted, cut_left, padded, printable,
    width_of, width_of_row_names,
};

const NAME_MARGIN: usize = 3;

const MIN_NAME_WIDTH: usize = 20;

const BORDERS: u16 = 2;

const HEADER_AND_TOTAL: usize = 2;

pub fn wanted_height(app: &App) -> u16 {
    let depot_count = app
        .activite()
        .map_or(0, |activite| activite.grid().depots().len());
    let line_count = if depot_count == 0 {
        1
    } else {
        depot_count + HEADER_AND_TOTAL
    };

    u16::try_from(line_count)
        .unwrap_or(u16::MAX)
        .saturating_add(BORDERS)
}

pub fn render(frame: &mut Frame, app: &App, palette: Palette, area: Rect) {
    let is_focused = app.panel() == Panel::Grid;
    let block = Block::bordered()
        .title(" Grid ")
        .border_style(palette.border(is_focused));

    let Some(grid) = app.activite().map(ActiviteDuContributeur::grid) else {
        frame.render_widget(Paragraph::new(format!(" {READING}")).block(block), area);

        return;
    };

    if grid.is_empty() {
        frame.render_widget(Paragraph::new(format!(" {NO_ACTIVITY}")).block(block), area);

        return;
    }

    let inner = block.inner(area);
    let table = Table::fitting(&grid, app, usize::from(inner.width), inner.height.into());
    let block = block
        .title_bottom(table.hidden_depots_label())
        .title_bottom(Line::from(table.hidden_weeks_label()).right_aligned());

    frame.render_widget(
        Paragraph::new(table.lines(is_focused, palette)).block(block),
        area,
    );
}

struct Table<'a> {
    grid: &'a GrilleDActivite,
    opened: SemaineIso,
    selected_row: usize,
    name_width: usize,
    rows: std::ops::Range<usize>,
    weeks: Vec<SemaineIso>,
}

impl<'a> Table<'a> {
    fn fitting(grid: &'a GrilleDActivite, app: &App, width: usize, height: usize) -> Self {
        let depot_count = grid.depots().len();
        let selected_row = app.selected_row().min(depot_count - 1);
        let rows = window(
            selected_row,
            height.saturating_sub(HEADER_AND_TOTAL),
            depot_count,
        );

        let weeks: Vec<SemaineIso> = grid.weeks().iter().copied().collect();
        let name_width = Self::name_width(grid, width, weeks.len());
        let opened_column = weeks
            .iter()
            .position(|week| *week <= app.opened())
            .unwrap_or(weeks.len() - 1);
        let columns = window(
            opened_column,
            width.saturating_sub(name_width + NAME_MARGIN) / CELL_WIDTH,
            weeks.len(),
        );

        Self {
            grid,
            opened: app.opened(),
            selected_row,
            name_width,
            rows,
            weeks: weeks[columns].to_vec(),
        }
    }

    fn name_width(grid: &GrilleDActivite, width: usize, week_count: usize) -> usize {
        let room = width.saturating_sub(week_count * CELL_WIDTH + NAME_MARGIN);

        width_of_row_names(grid).min(room.max(MIN_NAME_WIDTH))
    }

    fn lines(&self, is_focused: bool, palette: Palette) -> Vec<Line<'static>> {
        let mut lines = vec![self.header(palette)];

        for row in self.rows.clone() {
            let is_selected = is_focused && row == self.selected_row;

            lines.push(self.depot_line(&self.grid.depots()[row], is_selected, palette));
        }

        lines.push(self.total(palette));

        lines
    }

    fn header(&self, palette: Palette) -> Line<'static> {
        let mut spans = vec![Span::raw(self.title(""))];

        for week in &self.weeks {
            let style = if *week == self.opened {
                palette.accent().patch(palette.selection())
            } else {
                palette.muted()
            };

            spans.push(Span::raw(" "));
            spans.push(Span::styled(week.short_label(), style));
        }

        Line::from(spans)
    }

    fn depot_line(&self, depot: &Depot, is_selected: bool, palette: Palette) -> Line<'static> {
        let name = cut_left(&printable(depot.name()), self.name_width);
        let mut spans = vec![Span::raw(" ")];

        spans.push(if is_selected {
            Span::styled(name.clone(), palette.selection())
        } else {
            Span::raw(name.clone())
        });
        spans.push(Span::raw(
            " ".repeat(self.name_width + NAME_MARGIN - 1 - width_of(&name)),
        ));

        for week in &self.weeks {
            let intensity = self.grid.intensity(depot, *week);
            let count = blank_when_zero(intensity.commit_count());

            spans.push(Span::raw(" "));
            spans.push(Span::styled(
                format!("{count:>3}"),
                palette.level(intensity.level()),
            ));
        }

        Line::from(spans)
    }

    fn total(&self, palette: Palette) -> Line<'static> {
        let totals = self
            .weeks
            .iter()
            .map(|week| blank_when_zero(self.grid.week_total(*week)));

        Line::styled(
            format!("{}{}", self.title(TOTAL), cells(totals)),
            palette.accent(),
        )
    }

    fn title(&self, name: &str) -> String {
        format!(" {}", padded(name, self.name_width + NAME_MARGIN - 1))
    }

    fn hidden_depots_label(&self) -> String {
        let depot_count = self.grid.depots().len();

        if self.rows.len() == depot_count {
            return String::new();
        }

        format!(" {} of {} ", self.rows.len(), counted(depot_count, "repo"))
    }

    fn hidden_weeks_label(&self) -> String {
        let week_count = self.grid.weeks().len();

        if self.weeks.len() == week_count {
            return String::new();
        }

        format!(" {} of {} ", self.weeks.len(), counted(week_count, "week"))
    }
}

fn window(selected: usize, visible: usize, count: usize) -> std::ops::Range<usize> {
    let visible = visible.max(1).min(count);
    let start = (selected + 1).saturating_sub(visible);

    start..start + visible
}

#[cfg(test)]
mod tests {
    use super::window;

    #[test]
    fn it_should_start_from_the_first_item() {
        assert_eq!(0..5, window(4, 5, 12));
    }

    #[test]
    fn it_should_follow_the_selected_item() {
        assert_eq!(3..8, window(7, 5, 12));
        assert_eq!(7..12, window(11, 5, 12));
    }

    #[test]
    fn it_should_show_everything_when_there_is_room() {
        assert_eq!(0..3, window(2, 10, 3));
    }
}
