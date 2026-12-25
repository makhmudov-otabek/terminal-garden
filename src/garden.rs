use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::plant::{Plant, Species};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Garden {
    pub plant: Plant,
    last_updated: DateTime<Utc>,
}

impl Garden {
    pub fn new(seed: u64, now: DateTime<Utc>) -> Self {
        Self {
            plant: Plant::new(Species::Sunflower, seed),
            last_updated: now,
        }
    }

    /// Grows the garden by the time since the last update. The same step runs
    /// every tick and once at startup, which is how it catches up after being closed.
    pub fn advance_to(&mut self, now: DateTime<Utc>, speed: u32) {
        // `to_std` fails if the clock was moved back: skip growth, never undo it.
        let elapsed = (now - self.last_updated).to_std().unwrap_or_default();
        self.plant.grow(elapsed.as_secs_f64() * f64::from(speed));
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

    #[test]
    fn catches_up_after_being_closed() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::days(2), 1);
        assert_eq!(garden.plant.stage(), Stage::Mature);
    }

    #[test]
    fn many_small_steps_match_one_big_step() {
        let mut stepped = Garden::new(1, start());
        for minute in 1..=600 {
            stepped.advance_to(start() + TimeDelta::minutes(minute), 1);
        }
        let mut jumped = Garden::new(1, start());
        jumped.advance_to(start() + TimeDelta::minutes(600), 1);
        assert_eq!(stepped, jumped);
    }

    #[test]
    fn speed_multiplies_growth() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::seconds(10), 1000);
        assert_eq!(garden.plant.age_secs, 10_000.0);
    }

    #[test]
    fn clock_moved_back_does_not_shrink_the_plant() {
        let mut garden = Garden::new(1, start());
        garden.advance_to(start() + TimeDelta::hours(10), 1);
        let age = garden.plant.age_secs;
        garden.advance_to(start(), 1);
        assert_eq!(garden.plant.age_secs, age);
        // Growth carries on from the corrected time.
        garden.advance_to(start() + TimeDelta::seconds(5), 1);
        assert_eq!(garden.plant.age_secs, age + 5.0);
    }
}
