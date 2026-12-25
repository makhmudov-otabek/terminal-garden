use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Serialize};

use crate::{
    code::CodeLog,
    color::Theme,
    plant::{Plant, Species},
    weather,
};

pub const SPOTS: usize = 7;
pub const MIDDLE_SPOT: usize = SPOTS / 2;

/// The most time one update can add: ten years. Everything has bloomed long before
/// that, and it keeps a sped-up garden quick to open after a long break.
const MAX_STEP_SECS: f64 = 10.0 * 365.0 * 24.0 * 3600.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SavedGarden")]
pub struct Garden {
    /// One entry per spot, `None` where nothing is planted.
    pub spots: Vec<Option<Plant>>,
    last_updated: DateTime<Utc>,
    /// How far a sped-up garden has run ahead of the real clock. Always 0 for a
    /// normal garden.
    ahead_secs: f64,
    pub theme: Theme,
    pub code: CodeLog,
    /// Hours of extra growth that no plant has used yet.
    pub sunlight_hours: u32,
}

/// What a save file may contain: the current format, or the first version's
/// single `plant`.
#[derive(Deserialize)]
struct SavedGarden {
    spots: Option<Vec<Option<Plant>>>,
    plant: Option<Plant>,
    last_updated: DateTime<Utc>,
    #[serde(default)]
    ahead_secs: f64,
    #[serde(default)]
    theme: Theme,
    #[serde(default)]
    code: CodeLog,
    #[serde(default)]
    sunlight_hours: u32,
}

impl TryFrom<SavedGarden> for Garden {
    type Error = &'static str;

    fn try_from(saved: SavedGarden) -> Result<Self, Self::Error> {
        let spots = match (saved.spots, saved.plant) {
            (Some(mut spots), _) => {
                if spots.len() < SPOTS {
                    spots.resize(SPOTS, None);
                }
                spots
            }
            (None, Some(plant)) => with_plant_in_the_middle(plant),
            (None, None) => return Err("the save has no plants in it"),
        };
        Ok(Self {
            spots,
            last_updated: saved.last_updated,
            ahead_secs: saved.ahead_secs,
            theme: saved.theme,
            code: saved.code,
            sunlight_hours: saved.sunlight_hours,
        })
    }
}

fn with_plant_in_the_middle(plant: Plant) -> Vec<Option<Plant>> {
    let mut spots = vec![None; SPOTS];
    spots[MIDDLE_SPOT] = Some(plant);
    spots
}

impl Garden {
    /// A new garden starts with one sunflower.
    pub fn new(seed: u64, now: DateTime<Utc>) -> Self {
        Self {
            spots: with_plant_in_the_middle(Plant::new(Species::Sunflower, seed)),
            last_updated: now,
            ahead_secs: 0.0,
            theme: Theme::default(),
            code: CodeLog::default(),
            sunlight_hours: 0,
        }
    }

    /// The species that can be planted, in the order of their keys.
    pub fn unlocked(&self) -> Vec<Species> {
        let streak = self.code.longest_streak();
        Species::ALL
            .into_iter()
            .filter(|species| species.streak_needed() <= streak)
            .collect()
    }

    pub fn plants(&self) -> impl Iterator<Item = &Plant> {
        self.spots.iter().flatten()
    }

    /// The date and time inside the garden, which decide its weather and season.
    pub fn time(&self) -> DateTime<Utc> {
        TimeDelta::try_milliseconds((self.ahead_secs * 1000.0) as i64)
            .and_then(|ahead| self.last_updated.checked_add_signed(ahead))
            .unwrap_or(self.last_updated)
    }

    /// The same as `time`, in seconds since 1970.
    pub fn time_secs(&self) -> f64 {
        self.time().timestamp_millis() as f64 / 1000.0
    }

    /// Updates the garden by the time since the last update. The same step runs
    /// every tick and once at startup, which is how it catches up after being closed.
    pub fn advance_to(&mut self, now: DateTime<Utc>, speed: u32) {
        // `to_std` fails if the clock was moved back: skip growth, never undo it.
        let elapsed = (now - self.last_updated).to_std().unwrap_or_default();
        let real_secs = elapsed.as_secs_f64().min(MAX_STEP_SECS);
        let secs = (real_secs * f64::from(speed)).min(MAX_STEP_SECS);
        for (climate, piece) in weather::pieces(self.time_secs(), secs) {
            for plant in self.spots.iter_mut().flatten() {
                plant.pass_time(piece, climate);
            }
        }
        self.ahead_secs += secs - real_secs;

        // Sunlight waits in an empty garden until something is planted.
        if self.plants().next().is_some() {
            let hours = std::mem::take(&mut self.sunlight_hours);
            for plant in self.spots.iter_mut().flatten() {
                plant.age_secs += f64::from(hours) * 3600.0;
            }
        }
        self.last_updated = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::Stage;

    fn start() -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000, 0).unwrap()
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    fn first(garden: &Garden) -> &Plant {
        garden.plants().next().unwrap()
    }

    #[test]
    fn catches_up_after_being_closed() {
        let mut garden = Garden::new(1, start());
        garden.spots[0] = Some(Plant::new(Species::Tulip, 2));
        garden.advance_to(start() + TimeDelta::hours(37), 1);
        let stages: Vec<_> = garden.plants().map(Plant::stage).collect();
        assert_eq!(stages, [Stage::Blooming, Stage::Mature]);
    }

    #[test]
    fn many_small_steps_match_one_big_step() {
        // Twelve days, so the sunflower dries out and sees changing weather.
        let minutes = 12 * 24 * 60;
        let mut stepped = Garden::new(1, start());
        for minute in 1..=minutes {
            stepped.advance_to(start() + TimeDelta::minutes(minute), 1);
        }
        let mut jumped = Garden::new(1, start());
        jumped.advance_to(start() + TimeDelta::minutes(minutes), 1);
        let (a, b) = (first(&stepped), first(&jumped));
        assert!((a.age_secs - b.age_secs).abs() < 0.01);
        assert!((a.moisture - b.moisture).abs() < 1e-6);
    }

    #[test]
    fn speed_multiplies_growth() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::seconds(10), 1000);
        assert!(close(first(&garden).age_secs, 10_000.0));
        assert_eq!(garden.time(), start() + TimeDelta::seconds(10_000));
    }

    #[test]
    fn a_normal_garden_stays_on_the_real_clock() {
        let mut garden = Garden::new(1, start());
        for hours in [5, 2, 9000] {
            let now = start() + TimeDelta::hours(hours);
            garden.advance_to(now, 1);
            assert_eq!(garden.time(), now);
        }
    }

    #[test]
    fn sunlight_is_used_once_and_waits_for_a_plant() {
        let mut garden = Garden::new(1, start());
        garden.sunlight_hours = 3;
        garden.advance_to(start(), 1);
        garden.advance_to(start(), 1);
        assert_eq!(first(&garden).age_secs, 3.0 * 3600.0);

        garden.spots[MIDDLE_SPOT] = None;
        garden.sunlight_hours = 2;
        garden.advance_to(start(), 1);
        assert_eq!(garden.sunlight_hours, 2);
        garden.spots[0] = Some(Plant::new(Species::Fern, 1));
        garden.advance_to(start(), 1);
        assert_eq!(first(&garden).age_secs, 2.0 * 3600.0);
    }

    #[test]
    fn a_huge_absence_at_full_speed_is_safe() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::days(20_000), 1_000_000);
        assert_eq!(first(&garden).stage(), Stage::Blooming);
    }

    #[test]
    fn clock_moved_back_does_not_shrink_the_plant() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::hours(10), 1);
        let age = first(&garden).age_secs;
        garden.advance_to(start(), 1);
        assert_eq!(first(&garden).age_secs, age);
        // Growth carries on from the corrected time.
        garden.advance_to(start() + TimeDelta::seconds(5), 1);
        assert!(close(first(&garden).age_secs, age + 5.0));
    }

    #[test]
    fn opens_saves_from_the_first_version() {
        let old = r#"{
            "plant": { "species": "sunflower", "seed": 7, "age_secs": 5000.0 },
            "last_updated": "2026-12-25T21:17:43.443271981Z"
        }"#;
        let garden: Garden = serde_json::from_str(old).unwrap();
        assert_eq!(garden.spots.len(), SPOTS);
        let plant = garden.spots[MIDDLE_SPOT].as_ref().unwrap();
        assert_eq!(
            (plant.seed, plant.age_secs, plant.moisture),
            (7, 5000.0, 1.0)
        );
    }

    #[test]
    fn a_save_without_plants_or_spots_is_an_error() {
        let text = r#"{ "last_updated": "2026-12-25T21:17:43Z" }"#;
        assert!(serde_json::from_str::<Garden>(text).is_err());
    }
}
