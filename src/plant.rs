use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

const MINUTE: f64 = 60.0;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Sunflower,
}

impl Species {
    pub fn name(self) -> &'static str {
        match self {
            Species::Sunflower => "Sunflower",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Seed,
    Sprout,
    Young,
    Mature,
    Blooming,
}

impl Stage {
    pub fn name(self) -> &'static str {
        match self {
            Stage::Seed => "seed",
            Stage::Sprout => "sprout",
            Stage::Young => "young",
            Stage::Mature => "mature",
            Stage::Blooming => "blooming",
        }
    }

    /// The age in seconds at which this stage ends, or `None` for the last one.
    fn ends_at(self) -> Option<f64> {
        match self {
            Stage::Seed => Some(30.0 * MINUTE),
            Stage::Sprout => Some(6.0 * HOUR),
            Stage::Young => Some(DAY),
            Stage::Mature => Some(3.0 * DAY),
            Stage::Blooming => None,
        }
    }
}

/// Small differences between plants, always the same for the same seed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Traits {
    pub extra_height: u16,
    pub first_leaf_left: bool,
}

/// Only what can't be worked out is stored: the stage follows from the age,
/// and the traits follow from the seed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plant {
    pub species: Species,
    pub seed: u64,
    pub age_secs: f64,
}

impl Plant {
    pub fn new(species: Species, seed: u64) -> Self {
        Self {
            species,
            seed,
            age_secs: 0.0,
        }
    }

    pub fn grow(&mut self, secs: f64) {
        self.age_secs += secs;
    }

    pub fn stage(&self) -> Stage {
        [Stage::Seed, Stage::Sprout, Stage::Young, Stage::Mature]
            .into_iter()
            .find(|stage| stage.ends_at().is_some_and(|end| self.age_secs < end))
            .unwrap_or(Stage::Blooming)
    }

    pub fn secs_to_next_stage(&self) -> Option<f64> {
        self.stage().ends_at().map(|end| end - self.age_secs)
    }

    pub fn traits(&self) -> Traits {
        let mut rng = ChaCha8Rng::seed_from_u64(self.seed);
        Traits {
            extra_height: rng.random_range(0..=2),
            first_leaf_left: rng.random_bool(0.5),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_changes_exactly_at_each_boundary() {
        let cases = [
            (0.0, Stage::Seed),
            (30.0 * MINUTE - 1.0, Stage::Seed),
            (30.0 * MINUTE, Stage::Sprout),
            (6.0 * HOUR, Stage::Young),
            (DAY, Stage::Mature),
            (3.0 * DAY - 1.0, Stage::Mature),
            (3.0 * DAY, Stage::Blooming),
            (365.0 * DAY, Stage::Blooming),
        ];
        for (age, expected) in cases {
            let mut plant = Plant::new(Species::Sunflower, 1);
            plant.grow(age);
            assert_eq!(plant.stage(), expected, "at age {age}");
        }
    }

    #[test]
    fn same_seed_gives_same_traits_and_seeds_differ() {
        let traits = |seed| Plant::new(Species::Sunflower, seed).traits();
        assert_eq!(traits(42), traits(42));
        assert!((0..20).any(|seed| traits(seed) != traits(42)));
    }
}
