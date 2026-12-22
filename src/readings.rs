use crate::domain::{ActiviteDuContributeur, Periode, SemaineDActivite, SemaineIso};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wanted {
    pub grid: Periode,
    pub older_week: Option<Periode>,
}

impl Wanted {
    fn periods(&self) -> impl Iterator<Item = &Periode> {
        std::iter::once(&self.grid).chain(&self.older_week)
    }
}

#[derive(Debug)]
pub struct Readings {
    wanted: Wanted,
    grid: Option<ActiviteDuContributeur>,
    older_week: Option<ActiviteDuContributeur>,
    awaited: Vec<Periode>,
    has_new_request: bool,
}

impl Readings {
    pub fn starting_with(wanted: Wanted) -> Self {
        let mut readings = Self {
            wanted: wanted.clone(),
            grid: None,
            older_week: None,
            awaited: vec![],
            has_new_request: false,
        };
        readings.want(wanted);

        readings
    }

    pub fn want(&mut self, wanted: Wanted) {
        self.wanted = wanted;
        self.awaited
            .retain(|period| self.wanted.periods().any(|wanted| wanted == period));
        self.older_week
            .take_if(|activite| self.wanted.older_week.as_ref() != Some(activite.period()));

        let missing = self
            .wanted
            .periods()
            .filter(|period| !self.knows(period) && !self.awaited.contains(period))
            .cloned()
            .collect();

        self.request(missing);
    }

    pub fn read_again(&mut self) {
        self.request(self.wanted.periods().cloned().collect());
    }

    pub fn receive(&mut self, activite: ActiviteDuContributeur) {
        self.awaited.retain(|period| period != activite.period());

        if *activite.period() == self.wanted.grid {
            self.grid = Some(activite);
        } else if self.wanted.older_week.as_ref() == Some(activite.period()) {
            self.older_week = Some(activite);
        }
    }

    pub fn take_request(&mut self) -> Option<Vec<Periode>> {
        std::mem::take(&mut self.has_new_request).then(|| self.awaited.clone())
    }

    pub fn grid(&self) -> Option<&ActiviteDuContributeur> {
        self.grid.as_ref()
    }

    pub fn week(&self, week: SemaineIso) -> Option<&SemaineDActivite> {
        self.known()
            .find_map(|activite| activite.week_of(week).ok())
    }

    pub fn are_under_way(&self) -> bool {
        !self.awaited.is_empty()
    }

    fn known(&self) -> impl Iterator<Item = &ActiviteDuContributeur> {
        self.grid.iter().chain(&self.older_week)
    }

    fn knows(&self, period: &Periode) -> bool {
        self.known().any(|activite| activite.period() == period)
    }

    fn request(&mut self, periods: Vec<Periode>) {
        for period in periods {
            self.has_new_request = true;

            if !self.awaited.contains(&period) {
                self.awaited.push(period);
            }
        }
    }
}
