use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use crate::domain::{ActiviteDuContributeur, Periode};
use chrono::Local;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, Event as TerminalEvent, KeyEvent};

use crate::app::App;
use crate::command::Command;
use crate::reader::ActiviteReader;
use crate::ui::{self, Palette};

enum Event {
    Key(KeyEvent),
    Redraw,
    Read(ActiviteDuContributeur),
    Broken(io::Error),
}

pub fn run(
    terminal: &mut DefaultTerminal,
    mut app: App,
    reader: ActiviteReader,
    palette: Palette,
) -> io::Result<()> {
    let context = reader.describe();
    let (sender, events) = mpsc::channel();
    let (requests, asked) = mpsc::channel();

    listen_to_the_terminal(sender.clone());
    read_on_demand(reader, asked, sender);

    while app.is_running() {
        if let Some(periods) = app.take_request() {
            requests.send(periods).map_err(io::Error::other)?;
        }

        terminal.draw(|frame| ui::render(frame, &mut app, &context, palette))?;

        match events.recv().map_err(io::Error::other)? {
            Event::Key(key) => {
                if let Some(command) = Command::from_key(key) {
                    app.obey(command, Local::now().date_naive());
                }
            }
            Event::Redraw => {}
            Event::Read(activite) => app.receive(activite),
            Event::Broken(failure) => return Err(failure),
        }
    }

    Ok(())
}

fn listen_to_the_terminal(events: Sender<Event>) {
    thread::spawn(move || {
        loop {
            let event = match event::read() {
                Ok(TerminalEvent::Key(key)) if key.is_press() => Event::Key(key),
                Ok(_) => Event::Redraw,
                Err(failure) => Event::Broken(failure),
            };
            let is_broken = matches!(event, Event::Broken(_));

            if events.send(event).is_err() || is_broken {
                return;
            }
        }
    });
}

fn read_on_demand(reader: ActiviteReader, asked: Receiver<Vec<Periode>>, events: Sender<Event>) {
    thread::spawn(move || {
        while let Ok(first) = asked.recv() {
            let latest = asked.try_iter().last().unwrap_or(first);

            for period in latest {
                let event = match catch_unwind(AssertUnwindSafe(|| reader.read(&period))) {
                    Ok(activite) => Event::Read(activite),
                    Err(_) => Event::Broken(io::Error::other("Cannot read the repositories")),
                };

                if events.send(event).is_err() {
                    return;
                }
            }
        }
    });
}
