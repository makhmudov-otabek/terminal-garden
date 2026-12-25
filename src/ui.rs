use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

use crate::{
    app::App,
    art::{Row, WIDTH, plant_rows},
    color::{Rgb, Theme, color, mix},
    plant::{Plant, Species},
    scenery::{Canvas, Scene},
    visitors,
};

const DRY_SOIL: Rgb = (135, 105, 75);
const WET_SOIL: Rgb = (62, 40, 26);
const WATER: Color = Color::Rgb(90, 160, 230);
const WARNING: Color = Color::Rgb(240, 180, 80);

/// The widest plant plus a gap.
const SPOT_WIDTH: u16 = WIDTH as u16 + 1;

pub fn draw(frame: &mut Frame, app: &App, scene: &Scene) {
    let area = frame.area();
    let border = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(Color::Green))
        .title(Line::from(" Terminal Garden ").bold())
        .title_alignment(Alignment::Center)
        .title_bottom(Line::from(keys(app, area.width.saturating_sub(2))).dim());
    let inside = border.inner(area);
    frame.render_widget(border, area);

    // In a low window the text makes room for the plants.
    let status_height = u16::from(inside.height >= 12);
    let info_height = match inside.height {
        0..7 => 0,
        7..10 => 1,
        _ => 2,
    };
    let [status_area, sky_area, ground_area, info_area] = Layout::vertical([
        Constraint::Length(status_height),
        Constraint::Fill(1),
        Constraint::Length(2),
        Constraint::Length(info_height),
    ])
    .areas(inside);

    let status = Line::from(status(app, scene, inside.width));
    let status = match app.notice(scene.clock) {
        Some(notice) => Line::from(shorten(notice, inside.width)).fg(WARNING),
        None => status,
    };
    frame.render_widget(status.centered(), status_area);
    scene.draw(frame.buffer_mut(), sky_area);
    frame.render_widget(Block::new().bg(soil_color(0.5)), ground_area);

    let visible = visible_spots(inside.width, app.garden.spots.len(), app.cursor);
    let columns = vec![Constraint::Fill(1); visible.len()];
    let sky_columns = Layout::horizontal(&columns).split(sky_area);
    let ground_columns = Layout::horizontal(&columns).split(ground_area);
    let mut standing = Vec::new();
    for (column, index) in visible.enumerate() {
        let plant = app.garden.spots[index].as_ref();
        if let Some(plant) = plant {
            let spot = sky_columns[column];
            let middle = i32::from(spot.x - sky_area.x) + i32::from(spot.width) / 2;
            let height = i32::from(sky_area.height);
            standing.push(StandingPlant::new(plant, scene, middle, height));
        }
        let selected = index == app.cursor;
        let marker = match (selected, app.pollen == Some(index)) {
            (true, _) => "▲",
            (false, true) => "*",
            (false, false) => "",
        };
        draw_ground(frame, plant, marker, scene, ground_columns[column]);
    }

    // Visitors fly behind the plants, so they never punch holes in them.
    let blooms: Vec<_> = standing.iter().filter_map(|plant| plant.bloom).collect();
    let plants = app.garden.plants().count();
    let mut canvas = Canvas::new(frame.buffer_mut(), sky_area);
    visitors::draw(&mut canvas, scene, plants, &blooms);
    for plant in &standing {
        plant.draw(&mut canvas);
    }

    let info = Paragraph::new(info(app, scene, inside.width));
    frame.render_widget(info.centered(), info_area);

    for cell in &mut frame.buffer_mut().content {
        cell.fg = app.garden.theme.apply(cell.fg);
        cell.bg = app.garden.theme.apply(cell.bg);
    }
}

/// Cuts off the end of a text that is too long.
fn shorten(text: &str, width: u16) -> String {
    let width = usize::from(width);
    if text.chars().count() <= width {
        return text.to_string();
    }
    let start: String = text.chars().take(width.saturating_sub(1)).collect();
    start + "…"
}

/// The longest of the texts that fits, or nothing. List the longest first.
fn fit(width: u16, texts: impl IntoIterator<Item = String>) -> String {
    texts
        .into_iter()
        .find(|text| Line::from(text.as_str()).width() <= usize::from(width))
        .unwrap_or_default()
}

/// The spots that fit, scrolled so the cursor stays in view.
fn visible_spots(width: u16, spots: usize, cursor: usize) -> std::ops::Range<usize> {
    let count = usize::from(width / SPOT_WIDTH).clamp(1, spots);
    let start = cursor.saturating_sub(count / 2).min(spots - count);
    start..start + count
}

/// A plant placed in the sky area, swaying in the wind.
struct StandingPlant {
    /// Each row with the position of its left end.
    rows: Vec<(i32, i32, Row)>,
    /// Where its open flower is, if it has one.
    bloom: Option<(i32, i32)>,
}

impl StandingPlant {
    fn new(plant: &Plant, scene: &Scene, middle: i32, sky_height: i32) -> Self {
        let rows = plant_rows(plant);
        // If it's too tall, the roots are cut off rather than the flower.
        let top = (sky_height - rows.len() as i32).max(0);
        let phase = (plant.seed % 100) as f64;
        // The top three rows lean as one piece, so flower heads keep their shape.
        let bending = rows.len().saturating_sub(3) as f64;
        let lean = |row: usize| {
            if !plant.species.sways() || bending == 0.0 {
                return 0;
            }
            let above_roots = (rows.len() - 1 - row) as f64;
            scene.sway((above_roots / bending).min(1.0), phase)
        };

        let has_flower = plant.is_blooming() && plant.genes().flower != Species::Fern;
        let left = middle - (WIDTH / 2) as i32;
        Self {
            bloom: has_flower.then(|| (middle + lean(0), top + 1)),
            rows: rows
                .iter()
                .enumerate()
                .map(|(i, row)| (left + lean(i), top + i as i32, *row))
                .collect(),
        }
    }

    fn draw(&self, canvas: &mut Canvas) {
        for (left, y, row) in &self.rows {
            for (x, cell) in (*left..).zip(row) {
                if let Some((symbol, color)) = cell {
                    canvas.put(x, *y, *symbol, *color);
                }
            }
        }
    }
}

/// The soil under one spot is darker the wetter it is.
fn draw_ground(frame: &mut Frame, plant: Option<&Plant>, marker: &str, scene: &Scene, area: Rect) {
    let ground = Paragraph::new(vec![
        Line::from("▀".repeat(usize::from(area.width))).fg(scene.grass_color()),
        Line::from(marker).fg(Color::White).bold(),
    ]);
    let moisture = plant.map_or(0.5, |plant| plant.moisture);
    frame.render_widget(ground.centered().bg(soil_color(moisture)), area);
}

fn soil_color(moisture: f64) -> Color {
    color(mix(DRY_SOIL, WET_SOIL, moisture))
}

/// The keys that do something right now.
fn keys(app: &App, width: u16) -> String {
    let texts = if app.confirm_remove {
        [
            " x remove · any other key: keep ",
            " x again to remove ",
            " x? ",
        ]
    } else if app.pollen == Some(app.cursor) {
        [
            " ←→ go to another blooming plant · c cancel ",
            " ←→ second plant · c cancel ",
            " c cancel ",
        ]
    } else if app.pollen.is_some() && app.selected().is_some_and(Plant::is_blooming) {
        [
            " ←→ move · c cross these two · q quit ",
            " ←→ move · c cross ",
            " c cross ",
        ]
    } else if app.selected().is_some_and(Plant::is_blooming) {
        [
            " ←→ move · w water · c cross · x remove · t theme · q quit ",
            " w water · c cross · x remove ",
            " q quit ",
        ]
    } else if app.selected().is_some() {
        [
            " ←→ move · w water · x remove · t theme · q quit ",
            " w water · x remove · q quit ",
            " q quit ",
        ]
    } else {
        let last = app.garden.unlocked().len();
        let texts = [
            format!(" ←→ move · 1-{last} plant · t theme · q quit "),
            format!(" 1-{last} plant · q quit "),
            " q quit ".to_string(),
        ];
        return fit(width, texts);
    };
    fit(width, texts.map(String::from))
}

pub fn status(app: &App, scene: &Scene, width: u16) -> String {
    let count = app.garden.plants().count();
    let thirsty = app.garden.plants().filter(|p| p.is_thirsty()).count();
    let sky = format!("{} · {}", scene.sky().name(), scene.weather.name());
    let mut extra = String::new();
    if thirsty > 0 {
        extra += &format!(" · {thirsty} thirsty");
    }
    let streak = app.garden.code.current_streak(scene.today);
    if streak > 0 {
        extra += &format!(" · {streak}-day streak");
    }
    if scene.speed != 1 {
        extra += &format!(" · {}x", scene.speed);
    }
    let plants = format!("{count} plant{}", if count == 1 { "" } else { "s" });
    let season = scene.season.name();
    let theme = match app.garden.theme {
        Theme::Natural => String::new(),
        theme => format!(" · {} theme", theme.name()),
    };
    fit(
        width,
        [
            format!("{season} · {sky} · {plants}{extra}{theme}"),
            format!("{season} · {sky}{extra}"),
            format!("{sky}{extra}"),
            sky,
        ],
    )
}

/// The panel about the selected spot, most important line first.
fn info(app: &App, scene: &Scene, width: u16) -> Vec<Line<'static>> {
    let season = scene.season.name();
    let Some(plant) = app.selected() else {
        let unlocked = app.garden.unlocked();
        let list = |name: fn(Species) -> &'static str, gap: &str| {
            let choices: Vec<_> = (1..)
                .zip(&unlocked)
                .map(|(key, species)| format!("{key} {}", name(*species)))
                .collect();
            choices.join(gap)
        };
        let choices = [
            list(Species::name, " · "),
            list(Species::short_name, " "),
            format!("1-{} to plant", unlocked.len()),
        ];

        let in_season: Vec<_> = unlocked
            .iter()
            .filter(|species| species.favorite_season() == scene.season)
            .map(|species| species.name())
            .collect();
        let verb = if in_season.len() == 1 {
            "loves"
        } else {
            "love"
        };
        let in_season = format!("{} {verb} {season}", in_season.join(" and "));
        // Once commits are coming in, say what the next streak brings.
        let streak = app.garden.code.current_streak(scene.today);
        let hints = match Species::ALL.get(unlocked.len()) {
            Some(next) if streak > 0 => {
                let next = format!("{} at a {}-day streak", next.name(), next.streak_needed());
                vec![format!("{in_season} · {next}"), next]
            }
            _ => vec![in_season],
        };
        return vec![
            Line::from(fit(width, choices)),
            Line::from(fit(width, hints)),
        ];
    };

    let name = plant.name();
    if app.confirm_remove {
        let questions = [
            format!("Press x again to remove this {name}"),
            format!("Remove this {name}?"),
            "Remove?".to_string(),
        ];
        return vec![Line::from(fit(width, questions)).fg(WARNING)];
    }

    let stage = plant.stage().name();
    let short = format!("{name} · {stage}");
    let generation = match plant.genes().generation {
        0 | 1 => String::new(),
        n => format!("{name} · generation {n} · {stage}"),
    };
    let about = match plant.secs_to_next_stage(app.garden.time_secs()) {
        Some(secs) => {
            let left = duration(secs);
            let full = format!("{short} · next stage in {left}");
            let loves = if plant.species.favorite_season() == scene.season {
                format!("{full} · loves {season}")
            } else {
                full.clone()
            };
            let brief = format!("{stage} · {left}");
            fit(width, [loves, full, format!("{short} · {left}"), brief])
        }
        None if generation.is_empty() => fit(width, [short, stage.to_string()]),
        None => fit(width, [generation, short, stage.to_string()]),
    };

    let percent = format!(" {:.0}%", plant.moisture * 100.0);
    let warning = if plant.is_thirsty() {
        let room = width.saturating_sub(16 + percent.len() as u16);
        let texts = [" · thirsty, growing slowly", " · thirsty"];
        fit(room, texts.map(String::from))
    } else {
        String::new()
    };
    let filled = (plant.moisture * 10.0).round() as usize;
    let water = vec![
        Span::from("Water "),
        Span::from("█".repeat(filled)).fg(WATER),
        Span::from("░".repeat(10 - filled)).fg(WATER),
        Span::from(percent),
        Span::from(warning).fg(WARNING),
    ];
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
            today: chrono::NaiveDate::default(),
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
    fn text_is_never_cut_off() {
        let mut app = full_garden();
        app.garden.spots[1] = None;
        app.garden.spots[2].as_mut().unwrap().moisture = 0.1;
        app.garden.spots[3].as_mut().unwrap().age_secs = 10_000.0;
        for cursor in 0..SPOTS {
            for confirm_remove in [false, true] {
                app.cursor = cursor;
                app.confirm_remove = confirm_remove && app.selected().is_some();
                for width in 23..100 {
                    let scene = scene(Weather::Clear, 0.0);
                    assert!(!keys(&app, width).is_empty());
                    assert!(!status(&app, &scene, width).is_empty());
                    for line in info(&app, &scene, width) {
                        assert!(line.width() <= usize::from(width), "{width}: {line}");
                    }
                }
            }
        }
    }

    #[test]
    fn long_news_keeps_its_beginning() {
        assert_eq!(shorten("abc", 3), "abc");
        assert_eq!(shorten("abcdef", 4), "abc…");
        assert_eq!(shorten("абвгд", 3), "аб…");
    }

    #[test]
    fn removal_is_always_announced() {
        let mut app = new_app();
        app.confirm_remove = true;
        for (width, height) in [(80, 24), (30, 9), (22, 5), (8, 4)] {
            let screen = screen(&app, width, height);
            assert!(screen.contains(" x"), "{width}x{height}\n{screen}");
        }
    }

    #[test]
    fn the_theme_recolors_the_picture() {
        let mut app = new_app();
        let mut picture = |theme| {
            app.garden.theme = theme;
            let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
            let scene = scene(Weather::Clear, 0.0);
            terminal.draw(|frame| draw(frame, &app, &scene)).unwrap();
            terminal.backend().buffer()[(5, 5)].bg
        };
        assert_ne!(picture(Theme::Natural), picture(Theme::Sepia));
    }

    #[test]
    fn durations_are_readable() {
        assert_eq!(duration(1.0), "1m");
        assert_eq!(duration(3_600.0), "1h 0m");
        assert_eq!(duration(90_000.0), "1d 1h");
    }
}
