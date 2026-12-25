#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    Dawn,
    Day,
    Dusk,
    Night,
}

impl Sky {
    /// `hour` is the local hour, from 0 to 23.
    pub fn at_hour(hour: u32) -> Self {
        match hour {
            5..8 => Sky::Dawn,
            8..18 => Sky::Day,
            18..21 => Sky::Dusk,
            _ => Sky::Night,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Sky::Dawn => "dawn",
            Sky::Day => "day",
            Sky::Dusk => "dusk",
            Sky::Night => "night",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_hour() {
        let cases = [
            (0, Sky::Night),
            (4, Sky::Night),
            (5, Sky::Dawn),
            (8, Sky::Day),
            (17, Sky::Day),
            (18, Sky::Dusk),
            (21, Sky::Night),
            (23, Sky::Night),
        ];
        for (hour, expected) in cases {
            assert_eq!(Sky::at_hour(hour), expected, "at hour {hour}");
        }
    }
}
