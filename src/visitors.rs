//! Small animals that come to a garden with plants in it. Like the weather, they are
//! worked out from the clock, so there is nothing to keep track of.

use std::f64::consts::PI;

use crate::{
    color::{color, mix},
    scenery::{Canvas, Scene},
    sky::Sky,
};

/// `blooms` are the positions of open flowers inside the canvas.
pub fn draw(canvas: &mut Canvas, scene: &Scene, plants: usize, blooms: &[(i32, i32)]) {
    // Nobody flies in the rain or snow.
    if plants == 0 || scene.is_overcast() {
        return;
    }
    match scene.sky() {
        Sky::Dawn | Sky::Day => {
            draw_butterflies(canvas, scene.clock, plants.div_ceil(2).min(3));
            draw_bees(canvas, scene.clock, blooms);
        }
        Sky::Dusk | Sky::Night => draw_fireflies(canvas, scene.clock, plants + 3),
    }
}

fn draw_butterflies(canvas: &mut Canvas, clock: f64, count: usize) {
    const COLORS: [(u8, u8, u8); 3] = [(255, 150, 200), (255, 215, 120), (170, 200, 255)];
    for (i, wings) in COLORS.into_iter().enumerate().take(count) {
        let own = i as f64;
        let phase = own * 2.1;
        // Two slow waves make a wandering path, and a quick one a flutter.
        let x = 0.5 + 0.3 * (clock * 0.11 + phase).sin() + 0.18 * (clock * 0.23 + own).sin();
        let y = 0.5 + 0.25 * (clock * 0.17 + phase * 2.0).sin();
        let flutter = 0.8 * (clock * 2.7 + own).sin();
        let shape = if (clock * 4.0 + own) as i64 % 2 == 0 {
            "▚▞"
        } else {
            "▞▚"
        };
        let x = x * f64::from(canvas.width());
        let y = y * f64::from(canvas.height()) + flutter;
        canvas.put_rows(x as i32, y as i32, &[shape], color(wings));
    }
}

/// Each open flower has one bee circling it.
fn draw_bees(canvas: &mut Canvas, clock: f64, blooms: &[(i32, i32)]) {
    for (i, (x, y)) in blooms.iter().enumerate() {
        let phase = i as f64 * 1.7;
        let dx = 4.5 * (clock * 1.1 + phase).cos();
        let dy = 1.6 * (clock * 2.3 + phase).sin();
        let bee = color((255, 235, 120));
        canvas.put(x + dx.round() as i32, y + dy.round() as i32, '¤', bee);
    }
}

fn draw_fireflies(canvas: &mut Canvas, clock: f64, count: usize) {
    for i in 0..count {
        let own = i as f64;
        let home = (own + 0.5) / count as f64;
        let x = home + 0.06 * (clock * 0.3 + own * 1.9).sin();
        let y = 0.72 + 0.22 * (clock * 0.21 + own * 2.7).sin();
        // They light up and go dark, each in its own rhythm.
        let glow = (clock * (0.9 + 0.07 * own) + own * PI / 3.0).sin();
        if glow > 0.0 {
            let light = mix((70, 85, 30), (225, 255, 120), glow);
            let x = x * f64::from(canvas.width());
            let y = y * f64::from(canvas.height());
            canvas.put(x as i32, y as i32, '•', color(light));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weather::{Season, Weather};
    use ratatui::{buffer::Buffer, layout::Rect};

    /// Every symbol seen over a minute.
    fn seen(hour: f64, weather: Weather, plants: usize, blooms: &[(i32, i32)]) -> String {
        let area = Rect::new(0, 0, 60, 15);
        let mut symbols = String::new();
        for tick in 0..600 {
            let scene = Scene {
                hour,
                season: Season::Spring,
                weather,
                clock: f64::from(tick) / 10.0,
                speed: 1,
                today: chrono::NaiveDate::default(),
            };
            let mut buffer = Buffer::empty(area);
            draw(&mut Canvas::new(&mut buffer, area), &scene, plants, blooms);
            symbols.extend(buffer.content.iter().map(|cell| cell.symbol()));
        }
        symbols
    }

    #[test]
    fn the_right_visitors_come_at_the_right_time() {
        let day = seen(12.0, Weather::Clear, 3, &[(20, 8)]);
        assert!(day.contains("▚▞") && day.contains("▞▚") && day.contains('¤'));
        assert!(!day.contains('•'));

        let night = seen(0.0, Weather::Clear, 3, &[(20, 8)]);
        assert!(night.contains('•'));
        assert!(!night.contains('¤') && !night.contains('▚'));

        assert!(!seen(12.0, Weather::Clear, 3, &[]).contains('¤'));
    }

    #[test]
    fn nobody_comes_to_an_empty_garden_or_in_bad_weather() {
        for (weather, plants) in [(Weather::Clear, 0), (Weather::Rain, 5), (Weather::Snow, 5)] {
            for hour in [0.0, 12.0] {
                let seen = seen(hour, weather, plants, &[]);
                assert!(seen.trim().is_empty(), "{weather:?} at {hour}");
            }
        }
    }
}
