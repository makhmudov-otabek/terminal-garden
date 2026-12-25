use serde::{Deserialize, Serialize};

use crate::{
    genes::Genes,
    weather::{self, Climate, Season, Weather},
};

const MINUTE: f64 = 60.0;
const HOUR: f64 = 60.0 * MINUTE;
const DAY: f64 = 24.0 * HOUR;

/// Below this much moisture a plant is thirsty.
const THIRSTY_BELOW: f64 = 0.25;
/// How fast a thirsty plant grows compared to a watered one.
const THIRSTY_GROWTH: f64 = 0.25;
/// How fast a plant grows in its favorite season.
const FAVORITE_SEASON_GROWTH: f64 = 1.5;
/// Seconds of rain it takes to soak completely dry soil.
const RAIN_FILLS_IN: f64 = 20.0 * HOUR;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Species {
    Sunflower,
    Fern,
    Cactus,
    Tulip,
    Moonflower,
    Bonsai,
}

impl Species {
    /// Every species, common ones first and then by the streak they need.
    pub const ALL: [Species; 6] = [
        Species::Sunflower,
        Species::Fern,
        Species::Cactus,
        Species::Tulip,
        Species::Moonflower,
        Species::Bonsai,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Species::Sunflower => "Sunflower",
            Species::Fern => "Fern",
            Species::Cactus => "Cactus",
            Species::Tulip => "Tulip",
            Species::Moonflower => "Moonflower",
            Species::Bonsai => "Bonsai",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Species::Sunflower => "Sun",
            Species::Fern => "Fern",
            Species::Cactus => "Cac",
            Species::Tulip => "Tul",
            Species::Moonflower => "Moon",
            Species::Bonsai => "Bon",
        }
    }

    /// Days in a row with a commit needed to unlock this species.
    pub fn streak_needed(self) -> u32 {
        match self {
            Species::Sunflower | Species::Fern | Species::Cactus | Species::Tulip => 0,
            Species::Moonflower => 3,
            Species::Bonsai => 7,
        }
    }

    /// The season in which this species grows fastest.
    pub fn favorite_season(self) -> Season {
        match self {
            Species::Tulip => Season::Spring,
            Species::Sunflower | Species::Moonflower => Season::Summer,
            Species::Fern | Species::Bonsai => Season::Autumn,
            Species::Cactus => Season::Winter,
        }
    }

    /// Whether the wind can move it. Woody and thick plants stand still.
    pub fn sways(self) -> bool {
        !matches!(self, Species::Cactus | Species::Bonsai)
    }

    /// How long each stage takes compared to a sunflower.
    fn slowness(self) -> f64 {
        match self {
            Species::Sunflower => 1.0,
            Species::Fern => 0.75,
            Species::Cactus => 2.0,
            Species::Tulip => 0.5,
            Species::Moonflower => 1.5,
            Species::Bonsai => 4.0,
        }
    }

    /// Seconds for freshly watered soil to dry out completely.
    fn dries_in(self) -> f64 {
        match self {
            Species::Sunflower => 2.0 * DAY,
            Species::Fern => 1.5 * DAY,
            Species::Cactus => 10.0 * DAY,
            Species::Tulip => 2.5 * DAY,
            Species::Moonflower => 2.0 * DAY,
            Species::Bonsai => 4.0 * DAY,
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

/// Only what can't be worked out is stored: the stage follows from the age,
/// and the looks follow from the seed unless the plant was crossed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Plant {
    pub species: Species,
    pub seed: u64,
    /// Seconds of healthy growth. Thirsty plants age more slowly.
    pub age_secs: f64,
    /// How wet the soil is, from 0 to 1. Saves from before watering don't have it.
    #[serde(default = "freshly_watered")]
    pub moisture: f64,
    /// Only for crossed plants. The others get theirs from the seed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genes: Option<Genes>,
}

fn freshly_watered() -> f64 {
    1.0
}

/// Growth in a constant climate, where thirst starts or ends at most once.
struct Growth {
    rate_before: f64,
    changes_after: f64,
    rate_after: f64,
}

impl Growth {
    fn secs_to_grow(&self, amount: f64) -> f64 {
        let secs = amount / self.rate_before;
        if secs <= self.changes_after {
            return secs;
        }
        let grown = self.changes_after * self.rate_before;
        self.changes_after + (amount - grown) / self.rate_after
    }
}

impl Plant {
    pub fn new(species: Species, seed: u64) -> Self {
        Self {
            species,
            seed,
            age_secs: 0.0,
            moisture: freshly_watered(),
            genes: None,
        }
    }

    pub fn genes(&self) -> Genes {
        self.genes
            .clone()
            .unwrap_or_else(|| Genes::from_seed(self.species, self.seed))
    }

    /// The species, or both of them for a plant with another's flower.
    pub fn name(&self) -> String {
        match &self.genes {
            Some(genes) if genes.flower != self.species => {
                format!("{} × {}", self.species.name(), genes.flower.name())
            }
            _ => self.species.name().to_string(),
        }
    }

    pub fn is_blooming(&self) -> bool {
        self.stage() == Stage::Blooming
    }

    /// Lets time pass in a constant climate. The moment the plant becomes thirsty,
    /// or stops being thirsty, is worked out exactly, so one long absence gives the
    /// same result as many short ticks.
    pub fn pass_time(&mut self, secs: f64, climate: Climate) {
        let growth = self.growth(climate);
        let before = growth.changes_after.min(secs);
        self.age_secs += before * growth.rate_before + (secs - before) * growth.rate_after;
        self.moisture = (self.moisture + secs * self.moisture_rate(climate)).clamp(0.0, 1.0);
    }

    /// How much the moisture changes each second. Rain soaks the soil, and snow
    /// keeps it from drying out.
    fn moisture_rate(&self, climate: Climate) -> f64 {
        match climate.weather {
            Weather::Rain => 1.0 / RAIN_FILLS_IN,
            Weather::Snow => 0.0,
            Weather::Clear | Weather::Cloudy | Weather::Wind => -1.0 / self.species.dries_in(),
        }
    }

    fn growth(&self, climate: Climate) -> Growth {
        let healthy = if climate.season == self.species.favorite_season() {
            FAVORITE_SEASON_GROWTH
        } else {
            1.0
        };
        let thirsty = healthy * THIRSTY_GROWTH;
        let to_limit = THIRSTY_BELOW - self.moisture;
        let rate = self.moisture_rate(climate);
        let changes_after = if self.is_thirsty() == (rate > 0.0) && rate != 0.0 {
            to_limit / rate
        } else {
            f64::INFINITY
        };
        let (rate_before, rate_after) = if self.is_thirsty() {
            (thirsty, healthy)
        } else {
            (healthy, thirsty)
        };
        Growth {
            rate_before,
            changes_after,
            rate_after,
        }
    }

    pub fn water(&mut self) {
        self.moisture = freshly_watered();
    }

    pub fn is_thirsty(&self) -> bool {
        self.moisture < THIRSTY_BELOW
    }

    pub fn stage(&self) -> Stage {
        let age = self.age_secs / self.species.slowness();
        [Stage::Seed, Stage::Sprout, Stage::Young, Stage::Mature]
            .into_iter()
            .find(|stage| stage.ends_at().is_some_and(|end| age < end))
            .unwrap_or(Stage::Blooming)
    }

    /// Time until the next stage if nobody waters the plant, taking the coming
    /// rain and seasons into account. `now` is in seconds since 1970.
    pub fn secs_to_next_stage(&self, now: f64) -> Option<f64> {
        let end = self.stage().ends_at()? * self.species.slowness();
        let mut plant = self.clone();
        let mut waited = 0.0;
        // Even a thirsty plant keeps growing, so this always gets there.
        for (climate, secs) in weather::pieces(now, f64::INFINITY) {
            let needed = plant.growth(climate).secs_to_grow(end - plant.age_secs);
            if needed <= secs {
                return Some(waited + needed);
            }
            plant.pass_time(secs, climate);
            waited += secs;
        }
        None
    }

    /// How far the plant has grown from a sprout (0) to its full size (1).
    pub fn maturity(&self) -> f64 {
        let age = self.age_secs / self.species.slowness();
        let ends_at = |stage: Stage| stage.ends_at().unwrap_or_default();
        let start = ends_at(Stage::Sprout);
        ((age - start) / (ends_at(Stage::Mature) - start)).clamp(0.0, 1.0)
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
    fn maturity_goes_from_sprout_to_bloom() {
        let at = |days: f64| {
            let mut plant = Plant::new(Species::Sunflower, 1);
            plant.age_secs = days * DAY;
            plant.maturity()
        };
        assert_eq!((at(0.0), at(0.25), at(3.0), at(99.0)), (0.0, 0.0, 1.0, 1.0));
        assert!(close(at(1.625), 0.5));
    }

    fn climate(season: Season, weather: Weather) -> Climate {
        Climate { season, weather }
    }

    #[test]
    fn dry_plants_grow_slowly_but_never_stop() {
        let clear = climate(Season::Winter, Weather::Clear);
        // A sunflower is thirsty after 1.5 days, then grows at a quarter speed.
        let mut plant = Plant::new(Species::Sunflower, 1);
        plant.pass_time(5.5 * DAY, clear);
        assert!(plant.is_thirsty());
        assert_eq!(plant.moisture, 0.0);
        assert!(close(plant.age_secs, 2.5 * DAY));
        plant.pass_time(100.0 * DAY, clear);
        assert_eq!(plant.stage(), Stage::Blooming);
    }

    #[test]
    fn watering_restores_full_growth() {
        let clear = climate(Season::Winter, Weather::Clear);
        let mut plant = Plant::new(Species::Fern, 1);
        plant.pass_time(10.0 * DAY, clear);
        let age = plant.age_secs;
        plant.water();
        assert!(!plant.is_thirsty());
        plant.pass_time(HOUR, clear);
        assert!(close(plant.age_secs, age + HOUR));
    }

    #[test]
    fn rain_waters_and_snow_keeps_the_soil_wet() {
        let mut plant = Plant::new(Species::Sunflower, 1);
        plant.moisture = 0.0;
        // Thirst ends a quarter of the way through a full soaking.
        plant.pass_time(RAIN_FILLS_IN, climate(Season::Spring, Weather::Rain));
        assert!(close(plant.moisture, 1.0));
        assert!(close(plant.age_secs, RAIN_FILLS_IN * (0.25 * 0.25 + 0.75)));

        plant.moisture = 0.6;
        plant.pass_time(DAY, climate(Season::Winter, Weather::Snow));
        assert_eq!(plant.moisture, 0.6);
    }

    #[test]
    fn plants_grow_faster_in_their_favorite_season() {
        for species in Species::ALL {
            let grown = |season| {
                let mut plant = Plant::new(species, 1);
                plant.pass_time(HOUR, climate(season, Weather::Clear));
                plant.age_secs
            };
            let favorites = [
                Season::Spring,
                Season::Summer,
                Season::Autumn,
                Season::Winter,
            ]
            .into_iter()
            .filter(|season| close(grown(*season), 1.5 * HOUR));
            assert_eq!(favorites.collect::<Vec<_>>(), [species.favorite_season()]);
        }
    }

    #[test]
    fn next_stage_countdown_is_right_whatever_the_weather() {
        // Start in different seasons to meet rain, snow and season changes.
        for start in (0..12).map(|month| 1.8e9 + f64::from(month) * 30.4 * DAY) {
            for species in Species::ALL {
                let mut plant = Plant::new(species, 1);
                let mut now = start;
                let mut wait = |plant: &mut Plant, secs: f64| {
                    for (climate, piece) in weather::pieces(now, secs) {
                        plant.pass_time(piece, climate);
                    }
                    now += secs;
                    now
                };
                let mut time = start;
                while let Some(secs) = plant.secs_to_next_stage(time) {
                    let stage = plant.stage();
                    wait(&mut plant, secs - 1.0);
                    assert_eq!(plant.stage(), stage, "{species:?} changed early");
                    time = wait(&mut plant, 1.01);
                    assert_ne!(plant.stage(), stage, "{species:?} changed late");
                }
            }
        }
    }
}
