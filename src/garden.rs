use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::plant::{Plant, Species};

pub const SPOTS: usize = 7;
pub const MIDDLE_SPOT: usize = SPOTS / 2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "SavedGarden")]
pub struct Garden {
    /// One entry per spot, `None` where nothing is planted.
    pub spots: Vec<Option<Plant>>,
    last_updated: DateTime<Utc>,
}

/// What a save file may contain: the current format, or the first version's
/// single `plant`.
#[derive(Deserialize)]
struct SavedGarden {
    spots: Option<Vec<Option<Plant>>>,
    plant: Option<Plant>,
    last_updated: DateTime<Utc>,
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
        }
    }

    pub fn plants(&self) -> impl Iterator<Item = &Plant> {
        self.spots.iter().flatten()
    }

    /// Updates the garden by the time since the last update. The same step runs
    /// every tick and once at startup, which is how it catches up after being closed.
    pub fn advance_to(&mut self, now: DateTime<Utc>, speed: u32) {
        // `to_std` fails if the clock was moved back: skip growth, never undo it.
        let elapsed = (now - self.last_updated).to_std().unwrap_or_default();
        let secs = elapsed.as_secs_f64() * f64::from(speed);
        for plant in self.spots.iter_mut().flatten() {
            plant.pass_time(secs);
        }
        self.last_updated = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plant::Stage;
    use chrono::TimeDelta;

    fn start() -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000, 0).unwrap()
    }

    fn first(garden: &Garden) -> &Plant {
        garden.plants().next().unwrap()
    }

    #[test]
    fn catches_up_after_being_closed() {
        let mut garden = Garden::new(1, start());
        garden.spots[0] = Some(Plant::new(Species::Tulip, 2));
        garden.advance_to(start() + TimeDelta::hours(36), 1);
        let stages: Vec<_> = garden.plants().map(Plant::stage).collect();
        assert_eq!(stages, [Stage::Blooming, Stage::Mature]);
    }

    #[test]
    fn many_small_steps_match_one_big_step() {
        // Four days, so the sunflower dries out on the way.
        let minutes = 4 * 24 * 60;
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
        assert_eq!(first(&garden).age_secs, 10_000.0);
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
        assert_eq!(first(&garden).age_secs, age + 5.0);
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
