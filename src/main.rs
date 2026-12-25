mod app;
mod art;
mod garden;
mod plant;
mod save;
mod sky;
mod ui;

use std::{io, path::Path, process::ExitCode, time::Duration};

use chrono::{Local, Timelike, Utc};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyEventKind},
};

use app::{App, Outcome};
use garden::Garden;
use sky::Sky;

const USAGE: &str = "\
A small garden that grows in your terminal, even while it's closed.

Usage: terminal-garden [--speed N]

  --speed N   Grow N times faster (1 to 1000000), for testing.
              Uses a separate save, so your real garden is not affected.
  --help      Show this help";

const TICK: Duration = Duration::from_millis(250);

#[derive(Debug, PartialEq)]
enum Command {
    Run { speed: u32 },
    Help,
}

fn main() -> ExitCode {
    let result = match parse_args(std::env::args().skip(1)) {
        Ok(Command::Run { speed }) => start(speed).map_err(|error| error.to_string()),
        Ok(Command::Help) => {
            println!("{USAGE}");
            Ok(())
        }
        Err(message) => Err(format!("{message}\n\n{USAGE}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Command, String> {
    let mut speed = 1;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--speed" => {
                speed = args
                    .next()
                    .and_then(|value| value.parse().ok())
                    .filter(|speed| (1..=1_000_000).contains(speed))
                    .ok_or("--speed needs a whole number from 1 to 1000000")?;
            }
            other => return Err(format!("unknown option: {other}")),
        }
    }
    Ok(Command::Run { speed })
}

fn start(speed: u32) -> io::Result<()> {
    let path = save::default_path(speed != 1)?;
    let garden = match save::load(&path)? {
        Some(garden) => garden,
        None => {
            // Save right away: even if the window is just closed, the planting
            // time is kept and the plant can catch up later.
            let garden = Garden::new(rand::random(), Utc::now());
            save::save(&path, &garden)?;
            garden
        }
    };

    let mut app = App::new(garden);

    // `init` switches to a full-screen view and also restores the terminal on a panic.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &path, speed);
    // Restore before returning, so an error is printed to a normal terminal.
    ratatui::restore();

    save::save(&path, &app.garden)?;
    result
}

/// The event loop: update, draw, wait for a key or the next tick, repeat until quit.
fn run(terminal: &mut DefaultTerminal, app: &mut App, path: &Path, speed: u32) -> io::Result<()> {
    loop {
        app.garden.advance_to(Utc::now(), speed);
        let sky = Sky::at_hour(Local::now().hour());
        terminal.draw(|frame| ui::draw(frame, app, sky, speed))?;

        if event::poll(TICK)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            match app.handle_key(key.code) {
                Outcome::Nothing => {}
                // Save now, so closing the window can't undo what you did.
                Outcome::Changed => save::save(path, &app.garden)?,
                Outcome::Quit => return Ok(()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Command, String> {
        parse_args(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn reads_options() {
        assert_eq!(parse(&[]), Ok(Command::Run { speed: 1 }));
        assert_eq!(
            parse(&["--speed", "1000"]),
            Ok(Command::Run { speed: 1000 })
        );
        assert_eq!(parse(&["--help"]), Ok(Command::Help));
    }

    #[test]
    fn rejects_bad_options() {
        for args in [
            &["--speed"][..],
            &["--speed", "0"],
            &["--speed", "fast"],
            &["--speed", "1000001"],
            &["--sped"],
        ] {
            assert!(parse(args).is_err(), "{args:?} should be rejected");
        }
    }
}
