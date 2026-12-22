use std::collections::HashSet;

use crate::domain::{ActiviteDuContributeur, Periode, SemaineDActivite, SemaineIso};
use chrono::NaiveDate;

use crate::command::Command;
use crate::detail_cursor::DetailCursor;
use crate::readings::{Readings, Wanted};

const DEPTHS: [usize; 5] = [4, 8, 12, 26, 52];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Grid,
    Detail,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Card {
    pub day: NaiveDate,
    pub depot: String,
}

impl Card {
    pub fn all_of(week: &SemaineDActivite) -> Vec<Self> {
        week.daily_breakdown()
            .iter()
            .flat_map(|day| {
                day.activities().iter().map(|activity| Self {
                    day: day.date(),
                    depot: activity.depot().name().to_owned(),
                })
            })
            .collect()
    }
}

#[derive(Debug)]
pub struct App {
    today: NaiveDate,
    depth: usize,
    opened: SemaineIso,
    readings: Readings,
    panel: Panel,
    selected_row: usize,
    detail: DetailCursor,
    unfolded: HashSet<Card>,
    is_help_open: bool,
    is_running: bool,
}

impl App {
    pub fn new(today: NaiveDate, depth: usize, opened: SemaineIso) -> Self {
        Self {
            today,
            depth,
            opened,
            readings: Readings::starting_with(Self::wanted(today, depth, opened)),
            panel: Panel::Grid,
            selected_row: 0,
            detail: DetailCursor::default(),
            unfolded: HashSet::new(),
            is_help_open: false,
            is_running: true,
        }
    }

    pub fn obey(&mut self, command: Command, today: NaiveDate) {
        self.today = today;

        if self.is_help_open {
            self.obey_from_help(command);
        } else {
            self.obey_from_panels(command);
        }

        self.readings
            .want(Self::wanted(self.today, self.depth, self.opened));
    }

    pub fn receive(&mut self, activite: ActiviteDuContributeur) {
        self.readings.receive(activite);
    }

    pub fn take_request(&mut self) -> Option<Vec<Periode>> {
        self.readings.take_request()
    }

    pub fn today(&self) -> NaiveDate {
        self.today
    }

    pub fn depth(&self) -> usize {
        self.depth
    }

    pub fn opened(&self) -> SemaineIso {
        self.opened
    }

    pub fn activite(&self) -> Option<&ActiviteDuContributeur> {
        self.readings.grid()
    }

    pub fn opened_week(&self) -> Option<&SemaineDActivite> {
        self.readings.week(self.opened)
    }

    pub fn panel(&self) -> Panel {
        self.panel
    }

    pub fn selected_row(&self) -> usize {
        self.selected_row
    }

    pub fn detail(&self) -> &DetailCursor {
        &self.detail
    }

    pub fn detail_mut(&mut self) -> &mut DetailCursor {
        &mut self.detail
    }

    pub fn is_unfolded(&self, card: &Card) -> bool {
        self.unfolded.contains(card)
    }

    pub fn is_reading(&self) -> bool {
        self.readings.are_under_way()
    }

    pub fn is_help_open(&self) -> bool {
        self.is_help_open
    }

    pub fn is_running(&self) -> bool {
        self.is_running
    }

    fn obey_from_help(&mut self, command: Command) {
        match command {
            Command::Quit => self.is_running = false,
            Command::Help | Command::Back => self.is_help_open = false,
            _ => {}
        }
    }

    fn obey_from_panels(&mut self, command: Command) {
        match command {
            Command::NewerWeek => {
                let newer = self.opened.next();

                if !newer.starts_after(self.today) {
                    self.open(newer);
                }
            }
            Command::OlderWeek => self.open(self.opened.previous()),
            Command::CurrentWeek => self.open(SemaineIso::from_date(self.today)),
            Command::Up => self.move_up(),
            Command::Down => self.move_down(),
            Command::PageUp => self.detail.page_up(),
            Command::PageDown => self.detail.page_down(),
            Command::SwitchPanel => {
                self.panel = match self.panel {
                    Panel::Grid => Panel::Detail,
                    Panel::Detail => Panel::Grid,
                };
            }
            Command::Open => match self.panel {
                Panel::Grid => self.enter_the_selected_depot(),
                Panel::Detail => self.toggle_the_selected_card(),
            },
            Command::Back => self.panel = Panel::Grid,
            Command::Deeper => {
                if let Some(deeper) = DEPTHS.into_iter().find(|depth| *depth > self.depth) {
                    self.depth = deeper;
                }
            }
            Command::Shallower => {
                if let Some(shallower) = DEPTHS.into_iter().rfind(|depth| *depth < self.depth) {
                    self.depth = shallower;
                }
            }
            Command::Refresh => self.readings.read_again(),
            Command::Help => self.is_help_open = true,
            Command::Quit => self.is_running = false,
        }
    }

    fn open(&mut self, week: SemaineIso) {
        if week != self.opened {
            self.opened = week;
            self.detail = DetailCursor::default();
        }
    }

    fn move_up(&mut self) {
        match self.panel {
            Panel::Grid => self.selected_row = self.selected_row.saturating_sub(1),
            Panel::Detail => self.detail.select_previous(),
        }
    }

    fn move_down(&mut self) {
        match self.panel {
            Panel::Grid => {
                let last_row = self.row_names().len().saturating_sub(1);

                self.selected_row = (self.selected_row + 1).min(last_row);
            }
            Panel::Detail => self.detail.select_next(self.cards().len()),
        }
    }

    fn enter_the_selected_depot(&mut self) {
        let selected = self.row_names().into_iter().nth(self.selected_row);
        let first_card = self
            .cards()
            .iter()
            .position(|card| Some(&card.depot) == selected.as_ref());

        self.detail.select(first_card.unwrap_or_default());
        self.panel = Panel::Detail;
    }

    fn toggle_the_selected_card(&mut self) {
        let Some(card) = self.cards().into_iter().nth(self.detail.card()) else {
            return;
        };

        self.detail.select(self.detail.card());

        if !self.unfolded.remove(&card) {
            self.unfolded.insert(card);
        }
    }

    fn row_names(&self) -> Vec<String> {
        self.activite()
            .into_iter()
            .flat_map(|activite| activite.grid().depots().to_vec())
            .map(|depot| depot.name().to_owned())
            .collect()
    }

    fn cards(&self) -> Vec<Card> {
        self.opened_week().map(Card::all_of).unwrap_or_default()
    }

    fn wanted(today: NaiveDate, depth: usize, opened: SemaineIso) -> Wanted {
        let grid =
            Periode::last_weeks(today, depth).expect("la profondeur vaut au moins une semaine");
        let older_week = (!grid.contains(opened)).then(|| Periode::for_week(opened));

        Wanted { grid, older_week }
    }
}
