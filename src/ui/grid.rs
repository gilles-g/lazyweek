use crate::domain::{ActiviteDuContributeur, Depot, GrilleDActivite, SemaineIso};
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph};

use super::{Palette, READING};
use crate::app::{App, Panel};
use crate::labels::{
    CELL_WIDTH, NO_ACTIVITY, blank_when_zero, cells, counted, cut_left, padded, printable,
    width_of, width_of_row_names,
};

const ALL_DEPOTS: &str = "All repos";

const NAME_MARGIN: usize = 3;

const MIN_NAME_WIDTH: usize = 20;

const BORDERS: u16 = 2;

const HEADER_AND_ALL_DEPOTS: usize = 2;

pub fn wanted_height(app: &App) -> u16 {
    let depot_count = app
        .activite()
        .map_or(0, |activite| activite.grid().depots().len());
    let line_count = if depot_count == 0 {
        1
    } else {
        depot_count + HEADER_AND_ALL_DEPOTS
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
    selected_row: Option<usize>,
    name_width: usize,
    rows: std::ops::Range<usize>,
    weeks: Vec<SemaineIso>,
}

impl<'a> Table<'a> {
    fn fitting(grid: &'a GrilleDActivite, app: &App, width: usize, height: usize) -> Self {
        let selected_row = grid
            .depots()
            .iter()
            .position(|depot| Some(depot) == app.selected_depot());
        let rows = window(
            selected_row.unwrap_or_default(),
            height.saturating_sub(HEADER_AND_ALL_DEPOTS),
            grid.depots().len(),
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

        width_of_row_names(grid, ALL_DEPOTS).min(room.max(MIN_NAME_WIDTH))
    }

    fn lines(&self, is_focused: bool, palette: Palette) -> Vec<Line<'static>> {
        let style_of = |row: Option<usize>| match (row == self.selected_row, is_focused) {
            (true, true) => palette.selection(),
            (true, false) => palette.accent(),
            (false, _) => Style::new(),
        };
        let mut lines = vec![
            self.header(palette),
            self.all_depots_line(style_of(None), palette),
        ];

        for row in self.rows.clone() {
            lines.push(self.depot_line(&self.grid.depots()[row], style_of(Some(row)), palette));
        }

        lines
    }

    fn header(&self, palette: Palette) -> Line<'static> {
        let mut spans = self.title("", Style::new());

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

    fn depot_line(&self, depot: &Depot, style: Style, palette: Palette) -> Line<'static> {
        let name = cut_left(&printable(depot.name()), self.name_width);
        let mut spans = self.title(&name, style);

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

    fn all_depots_line(&self, style: Style, palette: Palette) -> Line<'static> {
        let totals = self
            .weeks
            .iter()
            .map(|week| blank_when_zero(self.grid.week_total(*week)));
        let mut spans = self.title(ALL_DEPOTS, style);
        spans.push(Span::raw(cells(totals)));

        Line::from(spans).style(palette.accent())
    }

    fn title(&self, name: &str, style: Style) -> Vec<Span<'static>> {
        let margin = padded("", self.name_width + NAME_MARGIN - 1 - width_of(name));

        vec![
            Span::raw(" "),
            Span::styled(name.to_owned(), style),
            Span::raw(margin),
        ]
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
