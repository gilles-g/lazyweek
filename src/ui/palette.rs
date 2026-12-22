use crate::domain::NiveauDIntensite;
use ratatui::style::{Color, Modifier, Style};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Palette {
    Colored,
    Monochrome,
}

impl Palette {
    pub fn of_the_terminal() -> Self {
        if std::env::var_os("NO_COLOR").is_some_and(|value| !value.is_empty()) {
            Self::Monochrome
        } else {
            Self::Colored
        }
    }

    pub fn level(self, level: NiveauDIntensite) -> Style {
        let style = Style::new();

        match (self, level) {
            (_, NiveauDIntensite::None) => style,
            (Self::Colored, NiveauDIntensite::Low) => style.fg(Color::Blue),
            (Self::Colored, NiveauDIntensite::Medium) => style.fg(Color::White).bg(Color::Blue),
            (Self::Colored, NiveauDIntensite::High) => style
                .fg(Color::Black)
                .bg(Color::LightBlue)
                .add_modifier(Modifier::BOLD),
            (Self::Monochrome, NiveauDIntensite::Low) => style.add_modifier(Modifier::DIM),
            (Self::Monochrome, NiveauDIntensite::Medium) => style.add_modifier(Modifier::BOLD),
            (Self::Monochrome, NiveauDIntensite::High) => style.add_modifier(Modifier::REVERSED),
        }
    }

    pub fn accent(self) -> Style {
        let style = Style::new().add_modifier(Modifier::BOLD);

        match self {
            Self::Colored => style.fg(Color::Cyan),
            Self::Monochrome => style,
        }
    }

    pub fn muted(self) -> Style {
        Style::new().add_modifier(Modifier::DIM)
    }

    pub fn selection(self) -> Style {
        Style::new().add_modifier(Modifier::REVERSED)
    }

    pub fn border(self, is_focused: bool) -> Style {
        if is_focused {
            self.accent()
        } else {
            self.muted()
        }
    }
}
