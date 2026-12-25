use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    app::App,
    art::plant_lines,
    plant::{Plant, Species},
    scenery::Scene,
};

const DRY_SOIL: (u8, u8, u8) = (135, 105, 75);
const WET_SOIL: (u8, u8, u8) = (62, 40, 26);
const WATER: Color = Color::Rgb(90, 160, 230);
const WARNING: Color = Color::Rgb(240, 180, 80);

/// The widest plant plus a gap.
const SPOT_WIDTH: u16 = 8;

pub fn draw(frame: &mut Frame, app: &App, scene: &Scene) {
    let border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Green))
        .title(Line::from(" Terminal Garden ").bold())
        .title_alignment(Alignment::Center)
        .title_bottom(Line::from(" ←→ move · 1-4 plant · w water · x remove · q quit ").dim());
    let inside = border.inner(frame.area());
    frame.render_widget(border, frame.area());

    let [status_area, sky_area, ground_area, info_area] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Fill(1),
        Constraint::Length(2),
        Constraint::Length(2),
    ])
    .areas(inside);

    frame.render_widget(Line::from(status(app, scene)).centered(), status_area);
    scene.draw(frame.buffer_mut(), sky_area);
    frame.render_widget(Block::new().bg(soil_color(0.5)), ground_area);

    let visible = visible_spots(inside.width, app.garden.spots.len(), app.cursor);
    let columns = vec![Constraint::Fill(1); visible.len()];
    let sky_columns = Layout::horizontal(&columns).split(sky_area);
    let ground_columns = Layout::horizontal(&columns).split(ground_area);
    for (column, index) in visible.enumerate() {
        let plant = app.garden.spots[index].as_ref();
        if let Some(plant) = plant {
            draw_plant(frame, plant, scene, sky_columns[column], sky_area);
        }
        let selected = index == app.cursor;
        draw_ground(frame, plant, selected, scene, ground_columns[column]);
    }

    frame.render_widget(Paragraph::new(info(app, scene)).centered(), info_area);
}

/// The spots that fit, scrolled so the cursor stays in view.
fn visible_spots(width: u16, spots: usize, cursor: usize) -> std::ops::Range<usize> {
    let count = usize::from(width / SPOT_WIDTH).clamp(1, spots);
    let start = cursor.saturating_sub(count / 2).min(spots - count);
    start..start + count
}

/// Stands the plant on the bottom of its spot, swaying in the wind. If it's too
/// tall, the roots are cut off rather than the flower.
fn draw_plant(frame: &mut Frame, plant: &Plant, scene: &Scene, spot: Rect, sky: Rect) {
    let lines = plant_lines(plant);
    let height = lines.len().min(usize::from(spot.height));
    let phase = (plant.seed % 100) as f64;
    // The top three rows lean as one piece, so flower heads keep their shape.
    let bending = lines.len().saturating_sub(3) as f64;

    for (row, line) in lines.iter().take(height).enumerate() {
        let above_roots = (lines.len() - 1 - row) as f64;
        let lean = match plant.species {
            Species::Cactus => 0,
            _ if bending == 0.0 => 0,
            _ => scene.sway((above_roots / bending).min(1.0), phase),
        };
        // Only as wide as the plant, so its color doesn't spill onto rain or stars.
        let width = line.width() as u16;
        let left = spot.x + spot.width.saturating_sub(width) / 2;
        let area = Rect {
            x: left.saturating_add_signed(lean as i16),
            y: spot.bottom() - (height - row) as u16,
            width,
            height: 1,
        };
        frame.render_widget(line, area.intersection(sky));
    }
}

/// The soil under one spot is darker the wetter it is.
fn draw_ground(
    frame: &mut Frame,
    plant: Option<&Plant>,
    selected: bool,
    scene: &Scene,
    area: Rect,
) {
    let marker = if selected { "▲" } else { "" };
    let ground = Paragraph::new(vec![
        Line::from("▀".repeat(usize::from(area.width))).fg(scene.grass_color()),
        Line::from(marker).fg(Color::White).bold(),
    ]);
    let moisture = plant.map_or(0.5, |plant| plant.moisture);
    frame.render_widget(ground.centered().bg(soil_color(moisture)), area);
}

fn soil_color(moisture: f64) -> Color {
    let mix = |dry: u8, wet: u8| {
        (f64::from(dry) + (f64::from(wet) - f64::from(dry)) * moisture).round() as u8
    };
    Color::Rgb(
        mix(DRY_SOIL.0, WET_SOIL.0),
        mix(DRY_SOIL.1, WET_SOIL.1),
        mix(DRY_SOIL.2, WET_SOIL.2),
    )
}

fn status(app: &App, scene: &Scene) -> String {
    let count = app.garden.plants().count();
    let thirsty = app.garden.plants().filter(|p| p.is_thirsty()).count();
    let mut text = format!(
        "{} · {} · {} · {count} plant{}",
        scene.season.name(),
        scene.sky().name(),
        scene.weather.name(),
        if count == 1 { "" } else { "s" }
    );
    if thirsty > 0 {
        text += &format!(" · {thirsty} thirsty");
    }
    if scene.speed != 1 {
        text += &format!(" · {}x", scene.speed);
    }
    text
}

/// The two-line panel about the selected spot.
fn info(app: &App, scene: &Scene) -> Vec<Line<'static>> {
    let Some(plant) = app.selected() else {
        let in_season: String = Species::ALL
            .iter()
            .filter(|species| species.favorite_season() == scene.season)
            .map(|species| format!("{} loves {}", species.name(), scene.season.name()))
            .collect();
        let choices: Vec<_> = Species::ALL
            .iter()
            .enumerate()
            .map(|(i, species)| format!("{} {}", i + 1, species.name()))
            .collect();
        return vec![Line::from(in_season), Line::from(choices.join(" · "))];
    };

    let mut about = format!("{} · {}", plant.species.name(), plant.stage().name());
    if let Some(secs) = plant.secs_to_next_stage(app.garden.time_secs()) {
        about += &format!(" · next stage in {}", duration(secs));
        if plant.species.favorite_season() == scene.season {
            about += &format!(" · loves {}", scene.season.name());
        }
    }
    if app.confirm_remove {
        let question = format!("Press x again to remove this {}", plant.species.name());
        return vec![Line::from(about), Line::from(question).fg(WARNING)];
    }

    let filled = (plant.moisture * 10.0).round() as usize;
    let mut water = vec![
        Span::from("Water "),
        Span::from("█".repeat(filled)).fg(WATER),
        Span::from("░".repeat(10 - filled)).fg(WATER),
        Span::from(format!(" {:.0}%", plant.moisture * 100.0)),
    ];
    if plant.is_thirsty() {
        water.push(Span::from(" · thirsty, growing slowly").fg(WARNING));
    }
    vec![Line::from(about), Line::from(water)]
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
    use crate::{
        garden::{Garden, SPOTS},
        weather::{Season, Weather},
    };
    use chrono::DateTime;
    use ratatui::{Terminal, backend::TestBackend};

    /// A new garden in January, when sunflowers grow at their normal speed.
    fn new_app() -> App {
        let now = DateTime::from_timestamp(1_800_000_000, 0).unwrap();
        App::new(Garden::new(1, now))
    }

    fn scene(weather: Weather, clock: f64) -> Scene {
        Scene {
            hour: 12.0,
            season: Season::Winter,
            weather,
            clock,
            speed: 1,
        }
    }

    fn full_garden() -> App {
        let mut app = new_app();
        for (i, spot) in app.garden.spots.iter_mut().enumerate() {
            let mut plant = Plant::new(Species::ALL[i % 4], i as u64);
            plant.age_secs = 1_000_000.0;
            *spot = Some(plant);
        }
        app
    }

    fn screen(app: &App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| draw(frame, app, &scene(Weather::Clear, 0.0)))
            .unwrap();
        terminal.backend().to_string()
    }

    fn assert_shows(app: &App, texts: &[&str]) {
        let screen = screen(app, 80, 24);
        for text in texts {
            assert!(screen.contains(text), "missing {text:?} in\n{screen}");
        }
    }

    #[test]
    fn shows_the_selected_plant() {
        let app = new_app();
        assert_shows(
            &app,
            &[
                "Terminal Garden",
                "winter · day · clear · 1 plant",
                "Sunflower · seed · next stage in 30m",
                "100%",
                "q quit",
            ],
        );
    }

    #[test]
    fn shows_choices_thirst_and_removal() {
        let mut app = new_app();
        app.cursor = 0;
        assert_shows(
            &app,
            &[
                "Cactus loves winter",
                "1 Sunflower · 2 Fern · 3 Cactus · 4 Tulip",
            ],
        );

        app.cursor = crate::garden::MIDDLE_SPOT;
        app.garden.spots[app.cursor].as_mut().unwrap().moisture = 0.1;
        assert_shows(&app, &["1 thirsty", "10% · thirsty, growing slowly"]);

        app.confirm_remove = true;
        assert_shows(&app, &["Press x again to remove this Sunflower"]);
    }

    #[test]
    fn cursor_is_always_in_view() {
        for width in 0..100 {
            for cursor in 0..SPOTS {
                let visible = visible_spots(width, SPOTS, cursor);
                assert!(visible.contains(&cursor) && visible.end <= SPOTS);
            }
        }
    }

    #[test]
    fn tiny_terminals_do_not_crash() {
        let mut app = full_garden();
        for width in 1..30 {
            for height in 1..14 {
                app.cursor = usize::from(width) % SPOTS;
                screen(&app, width, height);
            }
        }
    }

    #[test]
    fn swaying_plants_never_leave_the_sky() {
        let app = full_garden();
        for tick in 0..100 {
            let scene = scene(Weather::Wind, f64::from(tick) / 5.0);
            for width in [10, 24, 58, 80] {
                let mut terminal = Terminal::new(TestBackend::new(width, 18)).unwrap();
                terminal.draw(|frame| draw(frame, &app, &scene)).unwrap();
                let buffer = terminal.backend().buffer();
                for y in 1..17 {
                    assert_eq!(buffer[(0, y)].symbol(), "│");
                    assert_eq!(buffer[(width - 1, y)].symbol(), "│");
                }
            }
        }
    }

    #[test]
    fn plants_do_not_color_the_snow_around_them() {
        let app = full_garden();
        for tick in 0..50 {
            let scene = scene(Weather::Snow, f64::from(tick));
            let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
            terminal.draw(|frame| draw(frame, &app, &scene)).unwrap();
            // The rows between the status line and the ground, inside the border.
            let buffer = terminal.backend().buffer();
            for (x, y) in (2..15).flat_map(|y| (1..79).map(move |x| (x, y))) {
                let cell = &buffer[(x, y)];
                if cell.symbol() == "·" {
                    assert_eq!(cell.fg, Color::Rgb(230, 235, 245), "at {x}, {y}");
                }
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
