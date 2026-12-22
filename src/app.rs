use std::collections::HashSet;

use crate::domain::{ActiviteDuContributeur, Depot, Periode, SemaineDActivite, SemaineIso};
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
    selected_depot: Option<Depot>,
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
            selected_depot: None,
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

    pub fn opened_week(&self) -> Option<SemaineDActivite> {
        let week = self.readings.week(self.opened)?;

        Some(match self.selected_depot() {
            Some(depot) => week.restricted_to(depot),
            None => week.clone(),
        })
    }

    pub fn panel(&self) -> Panel {
        self.panel
    }

    pub fn selected_depot(&self) -> Option<&Depot> {
        self.selected_depot
            .as_ref()
            .filter(|depot| self.depots().contains(depot))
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
                Panel::Grid => self.panel = Panel::Detail,
                Panel::Detail => self.toggle_the_selected_card(),
            },
            Command::Back => match self.panel {
                Panel::Grid => self.select(None),
                Panel::Detail => self.panel = Panel::Grid,
            },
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

    fn select(&mut self, depot: Option<Depot>) {
        if depot != self.selected_depot {
            self.selected_depot = depot;
            self.detail = DetailCursor::default();
        }
    }

    fn move_up(&mut self) {
        match self.panel {
            Panel::Grid => {
                let above = self
                    .selected_rank()
                    .and_then(|rank| rank.checked_sub(1))
                    .and_then(|rank| self.depots().into_iter().nth(rank));

                self.select(above);
            }
            Panel::Detail => self.detail.select_previous(),
        }
    }

    fn move_down(&mut self) {
        match self.panel {
            Panel::Grid => {
                let below = self.selected_rank().map_or(0, |rank| rank + 1);

                if let Some(depot) = self.depots().into_iter().nth(below) {
                    self.select(Some(depot));
                }
            }
            Panel::Detail => self.detail.select_next(self.cards().len()),
        }
    }

    fn selected_rank(&self) -> Option<usize> {
        let selected = self.selected_depot()?;

        self.depots().iter().position(|depot| depot == selected)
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

    fn depots(&self) -> Vec<Depot> {
        self.activite()
            .map(|activite| activite.grid().depots().to_vec())
            .unwrap_or_default()
    }

    fn cards(&self) -> Vec<Card> {
        self.opened_week()
            .map(|week| Card::all_of(&week))
            .unwrap_or_default()
    }

    fn wanted(today: NaiveDate, depth: usize, opened: SemaineIso) -> Wanted {
        let grid =
            Periode::last_weeks(today, depth).expect("la profondeur vaut au moins une semaine");
        let older_week = (!grid.contains(opened)).then(|| Periode::for_week(opened));

        Wanted { grid, older_week }
    }
}
