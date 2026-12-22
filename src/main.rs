use std::error::Error;
use std::io::{self, IsTerminal, Write};
use std::process::ExitCode;

use chrono::Local;
use clap::Parser;
use lazyweek::Configuration;
use lazyweek::app::App;
use lazyweek::arguments::Arguments;
use lazyweek::domain::{Periode, SemaineIso};
use lazyweek::reader::ActiviteReader;
use lazyweek::ui::Palette;
use lazyweek::{event_loop, report};

fn main() -> ExitCode {
    match run(&Arguments::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("lazyweek: {failure}");

            ExitCode::FAILURE
        }
    }
}

fn run(arguments: &Arguments) -> Result<(), Box<dyn Error>> {
    let configuration = load_configuration()?;
    let today = Local::now().date_naive();
    let depth = arguments
        .weeks
        .unwrap_or_else(|| configuration.default_week_count());
    let opened = arguments
        .week
        .unwrap_or_else(|| SemaineIso::from_date(today));

    if opened.starts_after(today) {
        return Err(format!(
            "Cannot open {}: it has not started yet",
            opened.identifier()
        )
        .into());
    }

    let reader = ActiviteReader::new(&configuration);

    if io::stdout().is_terminal() {
        let app = App::new(today, depth, opened);

        ratatui::run(|terminal| {
            event_loop::run(terminal, app, reader, Palette::of_the_terminal())
        })?;

        return Ok(());
    }

    let period = Periode::last_weeks(today, depth)?;

    match print_report(&reader, &period, opened) {
        Err(failure) if failure.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        printed => Ok(printed?),
    }
}

fn load_configuration() -> Result<Configuration, Box<dyn Error>> {
    let path = Configuration::file_path()?;

    Configuration::load_or_create()
        .and_then(Configuration::verified)
        .map_err(|failure| format!("{}: {failure}", path.display()).into())
}

fn print_report(reader: &ActiviteReader, period: &Periode, opened: SemaineIso) -> io::Result<()> {
    let activite = reader.read(period);
    let week = activite.week_of(opened).cloned().or_else(|_| {
        reader
            .read(&Periode::for_week(opened))
            .week_of(opened)
            .cloned()
    });
    let week = week.map_err(io::Error::other)?;

    let mut output = io::BufWriter::new(io::stdout().lock());
    writeln!(output, "lazyweek · {}\n", reader.describe())?;
    report::write(&mut output, &activite.grid(), &week)?;

    output.flush()
}
