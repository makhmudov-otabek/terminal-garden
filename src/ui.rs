use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    garden::Garden,
    plant::{Plant, Stage},
    sky::Sky,
};

const STEM: Color = Color::Rgb(70, 160, 60);
const PETAL: Color = Color::Rgb(255, 200, 40);
const SEED: Color = Color::Rgb(230, 200, 150);
const SOIL: Color = Color::Rgb(92, 62, 40);
const GRASS: Color = Color::Rgb(60, 120, 50);

pub fn draw(frame: &mut Frame, garden: &Garden, sky: Sky, speed: u32) {
    let border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Green))
        .title(Line::from(" Terminal Garden ").bold())
        .title_alignment(Alignment::Center)
        .title_bottom(Line::from(" q: quit ").dim());
    let inside = border.inner(frame.area());
    frame.render_widget(border, frame.area());

    let [status_area, sky_area, ground_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(2),
    ])
    .areas(inside);

    frame.render_widget(
        Line::from(status(&garden.plant, sky, speed)).centered(),
        status_area,
    );
    frame.render_widget(
        Block::new().style(Style::new().bg(sky_color(sky))),
        sky_area,
    );
    draw_plant(frame, &garden.plant, sky_area);

    let width = usize::from(ground_area.width);
    let ground = Paragraph::new(vec![
        Line::from("▀".repeat(width)).fg(GRASS),
        Line::default(),
    ]);
    frame.render_widget(ground.bg(SOIL), ground_area);
}

/// Stands the plant on the bottom of `area`. If it's too tall, the roots are cut
/// off rather than the flower.
fn draw_plant(frame: &mut Frame, plant: &Plant, area: Rect) {
    let lines = plant_lines(plant);
    let height = (lines.len() as u16).min(area.height);
    let spot = Rect {
        y: area.bottom() - height,
        height,
        ..area
    };
    frame.render_widget(Paragraph::new(lines).centered(), spot);
}

/// The plant from top to bottom. Every row has an odd width, so stems line up.
fn plant_lines(plant: &Plant) -> Vec<Line<'static>> {
    let traits = plant.traits();
    let (top, stem_height): (Vec<Line>, u16) = match plant.stage() {
        Stage::Seed => (vec![Line::from("•").fg(SEED)], 0),
        Stage::Sprout => (vec![Line::from("╲│╱").fg(STEM)], 0),
        Stage::Young => (vec![Line::from("╲│╱").fg(STEM)], 2 + traits.extra_height),
        Stage::Mature => (vec![Line::from("(●)").fg(STEM)], 4 + traits.extra_height),
        Stage::Blooming => (
            vec![
                Line::from("╲ │ ╱").fg(PETAL),
                Line::from("──(@)──").fg(PETAL),
                Line::from("╱ │ ╲").fg(PETAL),
            ],
            4 + traits.extra_height,
        ),
    };

    let stem = (0..stem_height).map(|row| {
        let left = (row % 4 == 1) == traits.first_leaf_left;
        let text = match (row % 2 == 1, left) {
            (false, _) => "│",
            (true, true) => "╰─│  ",
            (true, false) => "  │─╯",
        };
        Line::from(text).fg(STEM)
    });

    top.into_iter().chain(stem).collect()
}

fn sky_color(sky: Sky) -> Color {
    match sky {
        Sky::Dawn => Color::Rgb(120, 70, 95),
        Sky::Day => Color::Rgb(35, 85, 135),
        Sky::Dusk => Color::Rgb(95, 45, 75),
        Sky::Night => Color::Rgb(12, 16, 40),
    }
}

fn status(plant: &Plant, sky: Sky, speed: u32) -> String {
    let mut text = format!("{} · {}", plant.species.name(), plant.stage().name());
    if let Some(secs) = plant.secs_to_next_stage() {
        text += &format!(" · next stage in {}", duration(secs));
    }
    text += &format!(" · {}", sky.name());
    if speed != 1 {
        text += &format!(" · {speed}x");
    }
    text
}

/// Rounds up to whole minutes, so it never shows "0m" while there is time left.
fn duration(secs: f64) -> String {
    let minutes = (secs / 60.0).ceil() as u64;
    match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, m) => format!("{m}m"),
        (0, h, m) => format!("{h}h {m}m"),
        (d, h, _) => format!("{d}d {h}h"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use ratatui::{Terminal, backend::TestBackend};

    fn screen(age: f64, width: u16, height: u16) -> String {
        let mut garden = Garden::new(1, Utc::now());
        garden.plant.grow(age);
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| draw(frame, &garden, Sky::Day, 1))
            .unwrap();
        terminal.backend().to_string()
    }

    #[test]
    fn shows_title_status_and_quit_hint() {
        let screen = screen(0.0, 60, 20);
        for text in ["Terminal Garden", "Sunflower · seed", "30m", "q: quit"] {
            assert!(screen.contains(text), "missing {text:?} in\n{screen}");
        }
    }

    #[test]
    fn every_stage_looks_different() {
        let ages = [0.0, 3_600.0, 30_000.0, 100_000.0, 300_000.0];
        let shapes = ages.map(|age| {
            let mut plant = Plant::new(crate::plant::Species::Sunflower, 1);
            plant.grow(age);
            plant_lines(&plant)
        });
        for pair in shapes.windows(2) {
            assert_ne!(pair[0], pair[1]);
        }
    }

    #[test]
    fn tiny_terminals_do_not_crash() {
        for width in 1..12 {
            for height in 1..12 {
                screen(300_000.0, width, height);
            }
        }
    }

    #[test]
    fn durations_are_readable() {
        assert_eq!(duration(1.0), "1m");
        assert_eq!(duration(3_600.0), "1h 0m");
        assert_eq!(duration(90_000.0), "1d 1h");
    }
}
