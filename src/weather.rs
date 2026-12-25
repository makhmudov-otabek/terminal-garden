use chrono::{DateTime, Datelike};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;

/// The weather changes at most once per block of three hours.
const BLOCK_SECS: f64 = 3.0 * 3600.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// Northern hemisphere seasons, from the month (1 to 12).
    fn of_month(month: u32) -> Self {
        match month {
            3..=5 => Season::Spring,
            6..=8 => Season::Summer,
            9..=11 => Season::Autumn,
            _ => Season::Winter,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }

    /// How likely each kind of weather is, in percent.
    fn odds(self) -> [(Weather, u32); 5] {
        let [clear, cloudy, rain, wind, snow] = match self {
            Season::Spring => [35, 25, 28, 12, 0],
            Season::Summer => [60, 18, 12, 10, 0],
            Season::Autumn => [30, 28, 27, 15, 0],
            Season::Winter => [35, 30, 5, 10, 20],
        };
        [
            (Weather::Clear, clear),
            (Weather::Cloudy, cloudy),
            (Weather::Rain, rain),
            (Weather::Wind, wind),
            (Weather::Snow, snow),
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    Clear,
    Cloudy,
    Rain,
    Wind,
    Snow,
}

impl Weather {
    pub fn name(self) -> &'static str {
        match self {
            Weather::Clear => "clear",
            Weather::Cloudy => "cloudy",
            Weather::Rain => "rain",
            Weather::Wind => "windy",
            Weather::Snow => "snow",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Climate {
    pub season: Season,
    pub weather: Weather,
}

impl Climate {
    /// The climate at a time given in seconds since 1970. It depends on nothing
    /// else, so weather that passed while the garden was closed can be replayed.
    pub fn at(secs: f64) -> Self {
        let block = (secs / BLOCK_SECS).floor();
        let date = DateTime::from_timestamp((block * BLOCK_SECS) as i64, 0).unwrap_or_default();
        let season = Season::of_month(date.month());

        let mut roll = ChaCha8Rng::seed_from_u64(block as u64).random_range(0..100);
        for (weather, chance) in season.odds() {
            if roll < chance {
                return Self { season, weather };
            }
            roll -= chance;
        }
        unreachable!("the odds of every season add up to 100")
    }
}

/// Splits a stretch of time into pieces with a constant climate, and gives the
/// length of each in seconds.
pub fn pieces(start: f64, secs: f64) -> impl Iterator<Item = (Climate, f64)> {
    let mut now = start;
    let mut left = secs;
    std::iter::from_fn(move || {
        if left <= 0.0 {
            return None;
        }
        let block_end = ((now / BLOCK_SECS).floor() + 1.0) * BLOCK_SECS;
        let climate = Climate::at(now);
        let length = (block_end - now).min(left);
        now = block_end;
        left -= length;
        Some((climate, length))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const YEAR_BLOCKS: u32 = 365 * 8;

    #[test]
    fn odds_add_up() {
        for month in 1..=12 {
            let odds = Season::of_month(month).odds();
            assert_eq!(odds.iter().map(|(_, chance)| chance).sum::<u32>(), 100);
        }
    }

    #[test]
    fn a_year_has_every_season_and_weather_but_no_summer_snow() {
        let year: Vec<_> = (0..YEAR_BLOCKS)
            .map(|block| Climate::at(1.8e9 + f64::from(block) * BLOCK_SECS))
            .collect();
        for season in [
            Season::Spring,
            Season::Summer,
            Season::Autumn,
            Season::Winter,
        ] {
            assert!(year.iter().any(|c| c.season == season));
        }
        for weather in [
            Weather::Clear,
            Weather::Cloudy,
            Weather::Rain,
            Weather::Wind,
            Weather::Snow,
        ] {
            assert!(year.iter().any(|c| c.weather == weather), "{weather:?}");
        }
        assert!(
            year.iter()
                .all(|c| c.weather != Weather::Snow || c.season == Season::Winter)
        );
    }

    #[test]
    fn pieces_cover_the_whole_stretch() {
        let pieces: Vec<_> = pieces(1.8e9 + 5000.0, 100_000.0).collect();
        let total: f64 = pieces.iter().map(|(_, secs)| secs).sum();
        assert!((total - 100_000.0).abs() < 0.001);
        assert!(pieces.iter().all(|(_, s)| *s > 0.0 && *s <= BLOCK_SECS));
        assert_eq!(super::pieces(1.8e9, 0.0).count(), 0);
    }
}
