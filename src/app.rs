use chrono::NaiveDate;
use ratatui::crossterm::event::KeyCode;

use crate::{
    code::Report,
    garden::{Garden, MIDDLE_SPOT},
    plant::{Plant, Species},
};

/// The garden plus everything that only matters while it's open.
pub struct App {
    pub garden: Garden,
    pub cursor: usize,
    /// Set after the first `x`, so one stray key can't remove days of growth.
    pub confirm_remove: bool,
    /// News for the player, each with the clock time at which it disappears.
    /// They are shown one after another.
    notices: Vec<(String, f64)>,
    /// Problems already shown, so they don't come back every minute.
    known_problems: Vec<String>,
}

const NOTICE_SECS: f64 = 6.0;

/// What the event loop should do after a key.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// The garden changed and should be saved.
    Changed,
    Quit,
}

impl App {
    pub fn new(garden: Garden) -> Self {
        Self {
            garden,
            cursor: MIDDLE_SPOT,
            confirm_remove: false,
            notices: Vec::new(),
            known_problems: Vec::new(),
        }
    }

    pub fn selected(&self) -> Option<&Plant> {
        self.garden.spots[self.cursor].as_ref()
    }

    pub fn notice(&self, clock: f64) -> Option<&str> {
        self.notices
            .iter()
            .find(|(_, until)| clock < *until)
            .map(|(text, _)| text.as_str())
    }

    /// Takes in what was found in the repositories. Returns whether the garden
    /// changed and should be saved.
    pub fn receive(&mut self, report: Report, today: NaiveDate, clock: f64) -> bool {
        let before = self.garden.clone();
        let earned = self.garden.code.record(&report.days, today);
        self.garden.sunlight_hours += earned;

        let mut news = Vec::new();
        if earned > 0 {
            let s = if earned == 1 { "" } else { "s" };
            news.push(format!("{earned} new commit{s}: +{earned}h of growth"));
        }
        for species in &self.garden.unlocked()[before.unlocked().len()..] {
            news.push(format!("{} unlocked!", species.name()));
        }
        if report.problems != self.known_problems {
            news.extend(report.problems.iter().cloned());
            self.known_problems = report.problems;
        }
        self.notices.retain(|(_, until)| clock < *until);
        for text in news {
            let start = self.notices.last().map_or(clock, |(_, until)| *until);
            self.notices.push((text, start + NOTICE_SECS));
        }
        self.garden != before
    }

    pub fn handle_key(&mut self, key: KeyCode) -> Outcome {
        // Any key other than a second `x` cancels the removal.
        let confirmed = std::mem::take(&mut self.confirm_remove);
        let unlocked = self.garden.unlocked();
        let last = self.garden.spots.len() - 1;
        let spot = &mut self.garden.spots[self.cursor];

        match key {
            KeyCode::Char('q') => return Outcome::Quit,
            KeyCode::Left => self.cursor = self.cursor.saturating_sub(1),
            KeyCode::Right => self.cursor = (self.cursor + 1).min(last),
            KeyCode::Char('t') => {
                self.garden.theme = self.garden.theme.next();
                return Outcome::Changed;
            }
            KeyCode::Char('w') => {
                if let Some(plant) = spot {
                    plant.water();
                    return Outcome::Changed;
                }
            }
            KeyCode::Char('x') if spot.is_some() => {
                if confirmed {
                    *spot = None;
                    return Outcome::Changed;
                }
                self.confirm_remove = true;
            }
            KeyCode::Char(key) if spot.is_none() => {
                if let Some(species) = species_for(key, &unlocked) {
                    *spot = Some(Plant::new(species, rand::random()));
                    return Outcome::Changed;
                }
            }
            _ => {}
        }
        Outcome::Nothing
    }
}

/// `1` is the first species, `2` the second, and so on.
fn species_for(key: char, unlocked: &[Species]) -> Option<Species> {
    let index = key.to_digit(10)?.checked_sub(1)?;
    unlocked.get(index as usize).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::garden::SPOTS;
    use chrono::Utc;

    fn app() -> App {
        App::new(Garden::new(1, Utc::now()))
    }

    fn press(app: &mut App, key: char) -> Outcome {
        app.handle_key(KeyCode::Char(key))
    }

    #[test]
    fn cursor_stops_at_both_ends() {
        let mut app = app();
        for _ in 0..20 {
            app.handle_key(KeyCode::Left);
        }
        assert_eq!(app.cursor, 0);
        for _ in 0..20 {
            app.handle_key(KeyCode::Right);
        }
        assert_eq!(app.cursor, SPOTS - 1);
    }

    #[test]
    fn plants_each_species_in_empty_spots_only() {
        let mut app = app();
        app.cursor = 0;
        for (key, species) in ['1', '2', '3', '4'].into_iter().zip(Species::ALL) {
            app.garden.spots[0] = None;
            assert_eq!(press(&mut app, key), Outcome::Changed);
            assert_eq!(app.selected().unwrap().species, species);
        }
        assert_eq!(press(&mut app, '1'), Outcome::Nothing);
        assert_eq!(app.selected().unwrap().species, Species::Tulip);
        app.garden.spots[0] = None;
        for key in ['0', '5', 'z', 'w', 'x'] {
            assert_eq!(press(&mut app, key), Outcome::Nothing);
        }
        assert!(app.selected().is_none());
    }

    fn day(n: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 5, n).unwrap()
    }

    fn report(days: std::ops::RangeInclusive<u32>, problems: &[&str]) -> Report {
        Report {
            days: days.map(|n| (day(n), 2)).collect(),
            problems: problems.iter().map(|p| p.to_string()).collect(),
        }
    }

    #[test]
    fn commits_bring_sunlight_and_unlock_rare_species() {
        let mut app = app();
        app.garden.spots[0] = None;
        app.cursor = 0;
        assert_eq!(press(&mut app, '5'), Outcome::Nothing);

        assert!(app.receive(report(8..=10, &[]), day(10), 0.0));
        assert_eq!(app.garden.sunlight_hours, 2);
        assert_eq!(app.notice(1.0), Some("2 new commits: +2h of growth"));
        assert_eq!(app.notice(7.0), Some("Moonflower unlocked!"));
        assert_eq!(app.notice(60.0), None);

        assert_eq!(press(&mut app, '6'), Outcome::Nothing);
        assert_eq!(press(&mut app, '5'), Outcome::Changed);
        assert_eq!(app.selected().unwrap().species, Species::Moonflower);

        // The same report a minute later is no news.
        assert!(!app.receive(report(8..=10, &[]), day(10), 60.0));
        assert_eq!(app.notice(61.0), None);
    }

    #[test]
    fn a_problem_is_shown_once() {
        let mut app = app();
        app.receive(report(1..=1, &["Can't read x"]), day(10), 0.0);
        assert_eq!(app.notice(1.0), Some("Can't read x"));
        app.receive(report(1..=1, &["Can't read x"]), day(10), 60.0);
        assert_eq!(app.notice(61.0), None);
    }

    #[test]
    fn theme_changes_and_is_saved_with_the_garden() {
        let mut app = app();
        let before = app.garden.theme;
        assert_eq!(press(&mut app, 't'), Outcome::Changed);
        assert_ne!(app.garden.theme, before);
        let text = serde_json::to_string(&app.garden).unwrap();
        let loaded: Garden = serde_json::from_str(&text).unwrap();
        assert_eq!(loaded.theme, app.garden.theme);
    }

    #[test]
    fn watering_fills_the_soil() {
        let mut app = app();
        app.garden.spots[MIDDLE_SPOT].as_mut().unwrap().moisture = 0.0;
        assert_eq!(press(&mut app, 'w'), Outcome::Changed);
        assert_eq!(app.selected().unwrap().moisture, 1.0);
    }

    #[test]
    fn removing_needs_two_presses_in_a_row() {
        let mut app = app();
        press(&mut app, 'x');
        press(&mut app, 'w');
        assert_eq!(press(&mut app, 'x'), Outcome::Nothing);
        assert!(app.selected().is_some());
        assert_eq!(press(&mut app, 'x'), Outcome::Changed);
        assert!(app.selected().is_none());
    }
}
