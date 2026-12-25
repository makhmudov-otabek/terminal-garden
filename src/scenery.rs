//! The sky behind the plants. Everything that moves is worked out from the clock,
//! so there is no animation state to keep or to fix up when the window is resized.

use std::f64::consts::PI;

use ratatui::{buffer::Buffer, layout::Rect, style::Color};

use crate::{
    sky::Sky,
    weather::{Season, Weather},
};

/// Everything outside the garden itself that affects how it's drawn.
#[derive(Debug, Clone, Copy)]
pub struct Scene {
    /// Local time of day in hours, from 0 up to 24.
    pub hour: f64,
    pub season: Season,
    pub weather: Weather,
    /// Seconds since the program started, for animation.
    pub clock: f64,
    pub speed: u32,
}

impl Scene {
    pub fn sky(&self) -> Sky {
        Sky::at_hour(self.hour as u32)
    }

    fn is_overcast(&self) -> bool {
        matches!(self.weather, Weather::Rain | Weather::Snow)
    }

    pub fn grass_color(&self) -> Color {
        if self.weather == Weather::Snow {
            return Color::Rgb(225, 232, 240);
        }
        match self.season {
            Season::Spring => Color::Rgb(95, 170, 70),
            Season::Summer => Color::Rgb(60, 130, 50),
            Season::Autumn => Color::Rgb(175, 125, 45),
            Season::Winter => Color::Rgb(125, 135, 110),
        }
    }

    pub fn sky_color(&self) -> Color {
        let (clear, gray) = match self.sky() {
            Sky::Dawn => (Color::Rgb(120, 70, 95), Color::Rgb(85, 72, 88)),
            Sky::Day => (Color::Rgb(35, 85, 135), Color::Rgb(68, 82, 98)),
            Sky::Dusk => (Color::Rgb(95, 45, 75), Color::Rgb(66, 50, 66)),
            Sky::Night => (Color::Rgb(12, 16, 40), Color::Rgb(22, 25, 38)),
        };
        if self.is_overcast() { gray } else { clear }
    }

    /// How far a plant leans sideways, in cells. `height` goes from 0 at the roots
    /// to 1 at the top, and `phase` keeps plants from moving in step.
    pub fn sway(&self, height: f64, phase: f64) -> i32 {
        let (strength, pace) = match self.weather {
            Weather::Wind => (1.4, 2.5),
            _ => (0.7, 0.8),
        };
        (strength * height * (self.clock * pace + phase).sin()).round() as i32
    }

    pub fn draw(&self, buffer: &mut Buffer, area: Rect) {
        // A tiny window may leave no room for the sky.
        if area.is_empty() {
            return;
        }
        buffer.set_style(area, ratatui::style::Style::new().bg(self.sky_color()));
        let mut canvas = Canvas { buffer, area };
        if !self.is_overcast() {
            if self.sky() == Sky::Night {
                self.draw_stars(&mut canvas);
            }
            self.draw_sun_or_moon(&mut canvas);
        }
        self.draw_clouds(&mut canvas);
        match self.weather {
            Weather::Rain => self.draw_rain(&mut canvas),
            Weather::Snow => self.draw_snow(&mut canvas),
            Weather::Wind => self.draw_gusts(&mut canvas),
            Weather::Clear | Weather::Cloudy => {}
        }
    }

    fn draw_stars(&self, canvas: &mut Canvas) {
        for x in 0..canvas.width() {
            for y in 0..canvas.height() {
                let star = noise(x, y);
                if star % 30 != 0 {
                    continue;
                }
                // Stars fade in and out slowly, each at its own moment.
                let phase = f64::from(star / 30 % 100) / 100.0 * 2.0 * PI;
                let glow = 150.0 + 70.0 * (self.clock * 0.7 + phase).sin();
                let glow = glow as u8;
                let symbol = if star / 30 % 5 == 0 { '+' } else { '·' };
                canvas.put(
                    x,
                    y,
                    symbol,
                    Color::Rgb(glow, glow, glow.saturating_add(20)),
                );
            }
        }
    }

    /// The sun crosses the sky from 5:00 to 21:00, and the moon does the rest.
    fn draw_sun_or_moon(&self, canvas: &mut Canvas) {
        let (progress, rows, color) = if self.sky() == Sky::Night {
            let progress = (self.hour - 21.0).rem_euclid(24.0) / 8.0;
            (progress, ["▄█▀ ", "▀█▄ "], Color::Rgb(225, 225, 200))
        } else {
            let progress = (self.hour - 5.0) / 16.0;
            (progress, ["▄██▄", "▀██▀"], Color::Rgb(255, 210, 90))
        };
        let x = progress * f64::from(canvas.width() - 4);
        // Low at both ends of the sky and highest in the middle.
        let y = (1.0 - (progress * PI).sin()) * f64::from(canvas.height() - 2) * 0.7;
        canvas.put_rows(x as i32, y as i32, &rows, color);
    }

    fn draw_clouds(&self, canvas: &mut Canvas) {
        const SHAPES: [[&str; 2]; 3] = [
            ["  ▄▟██▙▄  ", "▀▀▀▀▀▀▀▀▀▀"],
            [" ▄▟█▙▄▄ ", "▀▀▀▀▀▀▀▀"],
            ["  ▄▄▟██▙▄▟█▄ ", "▀▀▀▀▀▀▀▀▀▀▀▀▀"],
        ];
        let (per_100_columns, pace) = match self.weather {
            Weather::Clear => (0, 0.0),
            Weather::Wind => (3, 5.0),
            Weather::Cloudy => (6, 0.7),
            Weather::Rain | Weather::Snow => (9, 0.5),
        };
        let color = match (self.sky(), self.is_overcast()) {
            (Sky::Night, _) => Color::Rgb(52, 56, 74),
            (_, true) => Color::Rgb(120, 126, 136),
            (Sky::Day, false) => Color::Rgb(205, 215, 225),
            (_, false) => Color::Rgb(175, 145, 155),
        };
        if per_100_columns == 0 {
            return;
        }
        let count = (canvas.width() * per_100_columns / 100).max(1);
        let track = f64::from(canvas.width() + 13);
        for i in 0..count {
            let shape = &SHAPES[i as usize % SHAPES.len()];
            // Evenly spread, with a little noise, and drifting to the right.
            let home = (f64::from(i) + f64::from(noise(i, 7) % 60) / 100.0) / f64::from(count);
            let x = (home * track + self.clock * pace).rem_euclid(track) - 13.0;
            let y = noise(i, 11) as i32 % (canvas.height() / 4).max(1);
            canvas.put_rows(x as i32, y, shape, color);
        }
    }

    fn draw_rain(&self, canvas: &mut Canvas) {
        for i in 0..canvas.width() * canvas.height() / 22 {
            let x = noise(i, 1) as i32 % canvas.width();
            let pace = 14.0 + f64::from(noise(i, 2) % 8);
            let y = self.falling(canvas, i, pace);
            canvas.put(x, y, '│', Color::Rgb(110, 150, 200));
        }
    }

    fn draw_snow(&self, canvas: &mut Canvas) {
        for i in 0..canvas.width() * canvas.height() / 26 {
            let pace = 1.2 + f64::from(noise(i, 2) % 100) / 100.0;
            let drift = 2.0 * (self.clock * 0.6 + f64::from(i)).sin();
            let x = noise(i, 1) as i32 % canvas.width() + drift.round() as i32;
            let y = self.falling(canvas, i, pace);
            let symbol = if i % 3 == 0 { '*' } else { '·' };
            canvas.put(x, y, symbol, Color::Rgb(230, 235, 245));
        }
    }

    fn falling(&self, canvas: &Canvas, i: i32, pace: f64) -> i32 {
        let height = f64::from(canvas.height());
        (f64::from(noise(i, 3) % 1000) / 1000.0 * height + self.clock * pace).rem_euclid(height)
            as i32
    }

    fn draw_gusts(&self, canvas: &mut Canvas) {
        let track = f64::from(canvas.width() + 20);
        for i in 0..(canvas.height() / 2).max(1) {
            let start = f64::from(noise(i, 4) % 1000) / 1000.0 * track;
            let pace = 18.0 + f64::from(noise(i, 5) % 12);
            let x = (start + self.clock * pace).rem_euclid(track) - 10.0;
            let y = noise(i, 6) as i32 % canvas.height();
            canvas.put_rows(x as i32, y, &["──╌╌ ╌"], Color::Rgb(130, 150, 170));
        }
    }
}

/// Draws single characters inside an area and ignores anything outside it.
struct Canvas<'a> {
    buffer: &'a mut Buffer,
    area: Rect,
}

impl Canvas<'_> {
    fn width(&self) -> i32 {
        i32::from(self.area.width)
    }

    fn height(&self) -> i32 {
        i32::from(self.area.height)
    }

    fn put(&mut self, x: i32, y: i32, symbol: char, color: Color) {
        if (0..self.width()).contains(&x) && (0..self.height()).contains(&y) {
            let position = (self.area.x + x as u16, self.area.y + y as u16);
            self.buffer[position].set_char(symbol).set_fg(color);
        }
    }

    fn put_rows(&mut self, x: i32, y: i32, rows: &[&str], color: Color) {
        for (dy, row) in (0..).zip(rows) {
            for (dx, symbol) in (0..).zip(row.chars()) {
                if symbol != ' ' {
                    self.put(x + dx, y + dy, symbol, color);
                }
            }
        }
    }
}

/// A fixed, random-looking number for each pair of inputs.
fn noise(a: i32, b: i32) -> u32 {
    let mut n = (a as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((b as u32).wrapping_mul(0x85EB_CA77));
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    // Drop the sign bit, so the result also fits an i32.
    (n ^ (n >> 15)) >> 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_WEATHER: [Weather; 5] = [
        Weather::Clear,
        Weather::Cloudy,
        Weather::Rain,
        Weather::Wind,
        Weather::Snow,
    ];

    fn scene(hour: f64, weather: Weather, clock: f64) -> Scene {
        Scene {
            hour,
            season: Season::Winter,
            weather,
            clock,
            speed: 1,
        }
    }

    fn picture(scene: Scene, width: u16, height: u16) -> Buffer {
        let area = Rect::new(0, 0, width, height);
        let mut buffer = Buffer::empty(area);
        scene.draw(&mut buffer, area);
        buffer
    }

    #[test]
    fn sun_and_moon_are_whole_at_every_hour() {
        for minute in 0..24 * 60 {
            let hour = f64::from(minute) / 60.0;
            let buffer = picture(scene(hour, Weather::Clear, 0.0), 60, 12);
            let blocks = buffer
                .content
                .iter()
                .filter(|cell| "▄█▀".contains(cell.symbol()))
                .count();
            let expected = if scene(hour, Weather::Clear, 0.0).sky() == Sky::Night {
                6
            } else {
                8
            };
            assert_eq!(blocks, expected, "at hour {hour}");
        }
    }

    #[test]
    fn every_weather_looks_different() {
        let pictures = ALL_WEATHER.map(|weather| picture(scene(12.0, weather, 1.0), 60, 12));
        for i in 0..pictures.len() {
            for j in 0..i {
                assert_ne!(pictures[i], pictures[j]);
            }
        }
    }

    #[test]
    fn rain_snow_and_wind_move() {
        for weather in [Weather::Rain, Weather::Snow, Weather::Wind] {
            let at = |clock| picture(scene(12.0, weather, clock), 60, 12);
            assert_ne!(at(1.0), at(2.0), "{weather:?}");
        }
    }

    #[test]
    fn any_size_and_time_is_safe() {
        for weather in ALL_WEATHER {
            for (width, height) in [(0, 0), (0, 5), (5, 0), (1, 1), (3, 2), (300, 80)] {
                for clock in [0.0, 1e7] {
                    for hour in [0.0, 6.0, 12.0, 23.99] {
                        picture(scene(hour, weather, clock), width, height);
                    }
                }
            }
        }
    }

    #[test]
    fn plants_bend_at_the_top_and_stay_rooted() {
        let lean = |weather, height| {
            (0..200)
                .map(|t| scene(12.0, weather, f64::from(t) / 10.0).sway(height, 0.0))
                .max()
                .unwrap()
        };
        assert_eq!(lean(Weather::Wind, 0.0), 0);
        assert_eq!(lean(Weather::Clear, 1.0), 1);
        assert_eq!(lean(Weather::Wind, 1.0), 1);
        assert!(lean(Weather::Wind, 0.5) > lean(Weather::Clear, 0.5));
    }
}
