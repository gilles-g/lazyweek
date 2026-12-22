use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    NewerWeek,
    OlderWeek,
    CurrentWeek,
    Up,
    Down,
    PageUp,
    PageDown,
    SwitchPanel,
    Open,
    Back,
    Deeper,
    Shallower,
    Refresh,
    Help,
    Quit,
}

impl Command {
    pub fn from_key(key: KeyEvent) -> Option<Self> {
        if key.modifiers.contains(KeyModifiers::CONTROL) {
            return (key.code == KeyCode::Char('c')).then_some(Self::Quit);
        }

        match key.code {
            KeyCode::Left | KeyCode::Char('h') => Some(Self::NewerWeek),
            KeyCode::Right | KeyCode::Char('l') => Some(Self::OlderWeek),
            KeyCode::Up | KeyCode::Char('k') => Some(Self::Up),
            KeyCode::Down | KeyCode::Char('j') => Some(Self::Down),
            KeyCode::PageUp => Some(Self::PageUp),
            KeyCode::PageDown => Some(Self::PageDown),
            KeyCode::Tab => Some(Self::SwitchPanel),
            KeyCode::Enter => Some(Self::Open),
            KeyCode::Esc => Some(Self::Back),
            KeyCode::Char('t') => Some(Self::CurrentWeek),
            KeyCode::Char('+' | '=') => Some(Self::Deeper),
            KeyCode::Char('-') => Some(Self::Shallower),
            KeyCode::Char('r') => Some(Self::Refresh),
            KeyCode::Char('?') => Some(Self::Help),
            KeyCode::Char('q') => Some(Self::Quit),
            _ => None,
        }
    }
}
