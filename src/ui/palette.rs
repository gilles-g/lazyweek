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
            (Self::Colored, NiveauDIntensite::Medium) => {
                style.fg(Color::Blue).add_modifier(Modifier::REVERSED)
            }
            (Self::Colored, NiveauDIntensite::High) => style
                .fg(Color::Magenta)
                .add_modifier(Modifier::REVERSED | Modifier::BOLD),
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

#[cfg(test)]
mod tests {
    use super::Palette;
    use crate::domain::NiveauDIntensite;

    #[test]
    fn it_should_leave_the_contrast_to_the_terminal_theme() {
        let levels = [
            NiveauDIntensite::Low,
            NiveauDIntensite::Medium,
            NiveauDIntensite::High,
        ];

        for level in levels {
            assert_eq!(None, Palette::Colored.level(level).bg, "{level:?}");
        }
    }

    #[test]
    fn it_should_tell_filled_levels_apart_by_their_hue() {
        assert_ne!(
            Palette::Colored.level(NiveauDIntensite::Medium).fg,
            Palette::Colored.level(NiveauDIntensite::High).fg,
        );
    }
}
