use ratatui::crossterm::event::KeyCode;

use crate::{
    garden::{Garden, MIDDLE_SPOT},
    plant::{Plant, Species},
};

/// The garden plus everything that only matters while it's open.
pub struct App {
    pub garden: Garden,
    pub cursor: usize,
    /// Set after the first `x`, so one stray key can't remove days of growth.
    pub confirm_remove: bool,
}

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
        }
    }

    pub fn selected(&self) -> Option<&Plant> {
        self.garden.spots[self.cursor].as_ref()
    }

    pub fn handle_key(&mut self, key: KeyCode) -> Outcome {
        // Any key other than a second `x` cancels the removal.
        let confirmed = std::mem::take(&mut self.confirm_remove);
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
                if let Some(species) = species_for(key) {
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
fn species_for(key: char) -> Option<Species> {
    let index = key.to_digit(10)?.checked_sub(1)?;
    Species::ALL.get(index as usize).copied()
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
