use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

const MINUTE: f64 = 60.0;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

/// Below this much moisture a plant is thirsty.
const THIRSTY_BELOW: f64 = 0.25;
/// How fast a thirsty plant grows compared to a watered one.
const THIRSTY_GROWTH: f64 = 0.25;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Sunflower,
    Fern,
    Cactus,
    Tulip,
}

impl Species {
    pub const ALL: [Species; 4] = [
        Species::Sunflower,
        Species::Fern,
        Species::Cactus,
        Species::Tulip,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Sunflower => "Sunflower",
            Species::Fern => "Fern",
            Species::Cactus => "Cactus",
            Species::Tulip => "Tulip",
        }
    }

    /// How long each stage takes compared to a sunflower.
    fn slowness(self) -> f64 {
        match self {
            Species::Sunflower => 1.0,
            Species::Fern => 0.75,
            Species::Cactus => 2.0,
            Species::Tulip => 0.5,
        }
    }

    /// Seconds for freshly watered soil to dry out completely.
    fn dries_in(self) -> f64 {
        match self {
            Species::Sunflower => 2.0 * DAY,
            Species::Fern => 1.5 * DAY,
            Species::Cactus => 10.0 * DAY,
            Species::Tulip => 2.5 * DAY,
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

    /// The age in seconds at which a sunflower leaves this stage, or `None` for
    /// the last one.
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
    /// Seconds of healthy growth. Thirsty plants age more slowly.
    pub age_secs: f64,
    /// How wet the soil is, from 0 to 1. Saves from before watering don't have it.
    #[serde(default = "freshly_watered")]
    pub moisture: f64,
}

fn freshly_watered() -> f64 {
    1.0
}

impl Plant {
    pub fn new(species: Species, seed: u64) -> Self {
        Self {
            species,
            seed,
            age_secs: 0.0,
            moisture: freshly_watered(),
        }
    }

    /// Lets time pass. The moment the plant becomes thirsty is worked out exactly,
    /// so one long absence gives the same result as many short ticks.
    pub fn pass_time(&mut self, secs: f64) {
        let healthy = self.secs_until_thirsty().min(secs);
        self.age_secs += healthy + (secs - healthy) * THIRSTY_GROWTH;
        self.moisture = (self.moisture - secs / self.species.dries_in()).max(0.0);
    }

    pub fn water(&mut self) {
        self.moisture = freshly_watered();
    }

    pub fn is_thirsty(&self) -> bool {
        self.moisture < THIRSTY_BELOW
    }

    fn secs_until_thirsty(&self) -> f64 {
        ((self.moisture - THIRSTY_BELOW) * self.species.dries_in()).max(0.0)
    }

    pub fn stage(&self) -> Stage {
        let age = self.age_secs / self.species.slowness();
        [Stage::Seed, Stage::Sprout, Stage::Young, Stage::Mature]
            .into_iter()
            .find(|stage| stage.ends_at().is_some_and(|end| age < end))
            .unwrap_or(Stage::Blooming)
    }

    /// Real time until the next stage if the plant isn't watered again.
    pub fn secs_to_next_stage(&self) -> Option<f64> {
        let end = self.stage().ends_at()? * self.species.slowness();
        let growth = end - self.age_secs;
        let healthy = self.secs_until_thirsty().min(growth);
        Some(healthy + (growth - healthy) / THIRSTY_GROWTH)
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

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.001
    }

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
            plant.age_secs = age;
            assert_eq!(plant.stage(), expected, "at age {age}");
        }
    }

    #[test]
    fn species_grow_at_their_own_pace() {
        let bloomed = |species, days| {
            let mut plant = Plant::new(species, 1);
            plant.age_secs = days * DAY;
            plant.stage() == Stage::Blooming
        };
        assert!(bloomed(Species::Tulip, 1.5));
        assert!(!bloomed(Species::Sunflower, 1.5));
        assert!(!bloomed(Species::Cactus, 5.9));
        assert!(bloomed(Species::Cactus, 6.0));
    }

    #[test]
    fn same_seed_gives_same_traits_and_seeds_differ() {
        let traits = |seed| Plant::new(Species::Sunflower, seed).traits();
        assert_eq!(traits(42), traits(42));
        assert!((0..20).any(|seed| traits(seed) != traits(42)));
    }

    #[test]
    fn dry_plants_grow_slowly_but_never_stop() {
        // A sunflower is thirsty after 1.5 days, then grows at a quarter speed.
        let mut plant = Plant::new(Species::Sunflower, 1);
        plant.pass_time(5.5 * DAY);
        assert!(plant.is_thirsty());
        assert_eq!(plant.moisture, 0.0);
        assert!(close(plant.age_secs, 2.5 * DAY));
        plant.pass_time(100.0 * DAY);
        assert_eq!(plant.stage(), Stage::Blooming);
    }

    #[test]
    fn watering_restores_full_growth() {
        let mut plant = Plant::new(Species::Fern, 1);
        plant.pass_time(10.0 * DAY);
        let age = plant.age_secs;
        plant.water();
        assert!(!plant.is_thirsty());
        plant.pass_time(HOUR);
        assert!(close(plant.age_secs, age + HOUR));
    }

    #[test]
    fn next_stage_countdown_is_right_even_if_the_plant_dries_out() {
        for species in Species::ALL {
            let mut plant = Plant::new(species, 1);
            while let Some(secs) = plant.secs_to_next_stage() {
                let stage = plant.stage();
                plant.pass_time(secs - 1.0);
                assert_eq!(plant.stage(), stage, "{species:?} changed early");
                plant.pass_time(1.01);
                assert_ne!(plant.stage(), stage, "{species:?} changed late");
            }
        }
    }
}
