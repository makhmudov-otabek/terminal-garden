mod app;
mod art;
mod code;
mod color;
mod config;
mod garden;
mod genes;
mod plant;
mod save;
mod scenery;
mod sky;
#[cfg(test)]
mod testing;
mod ui;
mod visitors;
mod weather;

use std::{
    io,
    path::Path,
    process::ExitCode,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

use chrono::{DateTime, Local, Timelike, Utc};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyEventKind},
};

use app::{App, Outcome};
use code::Report;
use garden::Garden;
use scenery::Scene;
use weather::Climate;

const USAGE: &str = "\
A small garden that grows in your terminal, even while it's closed.

Usage: terminal-garden [status] [--speed N]

  status      Print a one-line summary and exit
  --speed N   Grow N times faster (1 to 1000000), for testing.
              Uses a separate save, so your real garden is not affected.
  --help      Show this help
  --version   Show the version";

const TICK: Duration = Duration::from_millis(100);

/// Above this speed days would flash by several times a second, so the sky stays
/// on the real clock instead.
const MAX_SKY_SPEED: u32 = 20_000;

#[derive(Debug, PartialEq)]
enum Command {
    Run { speed: u32 },
    Status { speed: u32 },
    Help,
    Version,
}

fn main() -> ExitCode {
    let result = match parse_args(std::env::args().skip(1)) {
        Ok(Command::Run { speed }) => start(speed).map_err(|error| error.to_string()),
        Ok(Command::Status { speed }) => print_status(speed).map_err(|error| error.to_string()),
        Ok(Command::Version) => {
            println!("terminal-garden {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Ok(Command::Help) => {
            println!("{USAGE}");
            if let Ok(path) = config::default_path() {
                println!(
                    "\nChoose the git repositories that feed your garden in\n{}",
                    path.display()
                );
            }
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
    let mut status = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(Command::Help),
            "--version" | "-V" => return Ok(Command::Version),
            "status" => status = true,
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
    Ok(if status {
        Command::Status { speed }
    } else {
        Command::Run { speed }
    })
}

/// Prints how the garden is doing now. Only looks: nothing is saved.
fn print_status(speed: u32) -> io::Result<()> {
    let Some(mut garden) = save::load(&save::default_path(speed != 1)?)? else {
        println!("no garden yet");
        return Ok(());
    };
    garden.advance_to(Utc::now(), speed);
    let scene = scene(&garden, speed, 0.0);
    println!("{}", ui::status(&App::new(garden), &scene, u16::MAX));
    Ok(())
}

fn start(speed: u32) -> io::Result<()> {
    let config = config::load_or_create(&config::default_path()?)?;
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
    let reports = code::watch(config);

    // `init` switches to a full-screen view and also restores the terminal on a panic.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app, &reports, &path, speed);
    // Restore before returning, so an error is printed to a normal terminal.
    ratatui::restore();

    save::save(&path, &app.garden)?;
    result
}

/// The event loop: update, draw, wait for a key or the next tick, repeat until quit.
fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    reports: &Receiver<Report>,
    path: &Path,
    speed: u32,
) -> io::Result<()> {
    let started = Instant::now();
    loop {
        let clock = started.elapsed().as_secs_f64();
        app.clock = clock;
        for report in reports.try_iter() {
            if app.receive(report, Local::now().date_naive(), clock) {
                save::save(path, &app.garden)?;
            }
        }
        app.garden.advance_to(Utc::now(), speed);
        let scene = scene(&app.garden, speed, clock);
        terminal.draw(|frame| ui::draw(frame, app, &scene))?;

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

fn scene(garden: &Garden, speed: u32, clock: f64) -> Scene {
    let shown: DateTime<Utc> = if speed > MAX_SKY_SPEED {
        Utc::now()
    } else {
        garden.time()
    };
    let local = shown.with_timezone(&Local);
    Scene {
        hour: f64::from(local.num_seconds_from_midnight()) / 3600.0,
        season: Climate::at(garden.time_secs()).season,
        weather: Climate::at(shown.timestamp() as f64).weather,
        clock,
        speed,
        today: Local::now().date_naive(),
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
        assert_eq!(parse(&["--version"]), Ok(Command::Version));
        assert_eq!(parse(&["status"]), Ok(Command::Status { speed: 1 }));
        assert_eq!(
            parse(&["status", "--speed", "5"]),
            Ok(Command::Status { speed: 5 })
        );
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
