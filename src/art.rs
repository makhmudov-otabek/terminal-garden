//! What each plant looks like.

use ratatui::{
    style::{Color, Stylize},
    text::{Line, Span},
};

use crate::plant::{Plant, Species, Stage};

const SEED: Color = Color::Rgb(230, 200, 150);
const DRY: Color = Color::Rgb(165, 140, 70);

/// The plant from top to bottom. Every row has an odd width, so centered rows
/// line up on the stem.
pub fn plant_lines(plant: &Plant) -> Vec<Line<'static>> {
    let stage = plant.stage();
    if stage == Stage::Seed {
        return vec![Line::from("•").fg(SEED)];
    }
    match plant.species {
        Species::Sunflower | Species::Tulip => flower(plant, stage),
        Species::Fern => fern(plant, stage),
        Species::Cactus => cactus(plant, stage),
    }
}

fn leaf_color(plant: &Plant) -> Color {
    if plant.is_thirsty() {
        return DRY;
    }
    match plant.species {
        Species::Sunflower => Color::Rgb(70, 160, 60),
        Species::Fern => Color::Rgb(50, 170, 95),
        Species::Cactus => Color::Rgb(60, 145, 90),
        Species::Tulip => Color::Rgb(95, 175, 90),
    }
}

fn petal_color(species: Species) -> Color {
    match species {
        Species::Sunflower => Color::Rgb(255, 200, 40),
        Species::Tulip => Color::Rgb(240, 80, 110),
        Species::Cactus | Species::Fern => Color::Rgb(255, 130, 190),
    }
}

/// Leaves that point up on a healthy plant hang down on a thirsty one.
fn hanging(row: &str) -> String {
    row.chars()
        .map(|c| match c {
            '╲' => '╱',
            '╱' => '╲',
            other => other,
        })
        .collect()
}

fn leaves(plant: &Plant, row: &str) -> Line<'static> {
    let text = if plant.is_thirsty() {
        hanging(row)
    } else {
        row.to_string()
    };
    Line::from(text).fg(leaf_color(plant))
}

fn flower(plant: &Plant, stage: Stage) -> Vec<Line<'static>> {
    let green = leaf_color(plant);
    let petal = petal_color(plant.species);
    let is_tulip = plant.species == Species::Tulip;
    let traits = plant.traits();

    // Thirsty flowers bend over and hang beside the stem.
    let bent = |head: &'static str, color| {
        vec![
            Line::from("   ╭─╮ ").fg(green),
            Line::from(vec![
                Span::from("   │").fg(green),
                Span::from(head).fg(color),
            ]),
        ]
    };

    let (mut lines, base_height) = match (stage, plant.is_thirsty()) {
        (Stage::Seed | Stage::Sprout, _) => return vec![leaves(plant, "╲│╱")],
        (Stage::Young, _) => (vec![leaves(plant, "╲│╱")], 2),
        (Stage::Mature, false) if is_tulip => (vec![Line::from("(^)").fg(green)], 3),
        (Stage::Mature, false) => (vec![Line::from("(●)").fg(green)], 4),
        (Stage::Mature, true) if is_tulip => (bent("(v)", green), 1),
        (Stage::Mature, true) => (bent("(●)", green), 2),
        (Stage::Blooming, false) if is_tulip => (
            vec![Line::from("▚▲▞").fg(petal), Line::from("▜█▛").fg(petal)],
            3,
        ),
        (Stage::Blooming, false) => (
            vec![
                Line::from("╲ │ ╱").fg(petal),
                Line::from("──(@)──").fg(petal),
                Line::from("╱ │ ╲").fg(petal),
            ],
            4,
        ),
        (Stage::Blooming, true) if is_tulip => (bent("▟█▙", petal), 1),
        (Stage::Blooming, true) => (bent("(@)", petal), 3),
    };

    let height = base_height + traits.extra_height;
    lines.extend((0..height).map(|row| {
        // Tulips have one pair of leaves at the bottom, sunflowers alternate.
        if is_tulip {
            return leaves(
                plant,
                if row + 1 == height {
                    "╲│╱"
                } else {
                    "│"
                },
            );
        }
        let left = (row % 4 == 1) == traits.first_leaf_left;
        leaves(
            plant,
            match (row % 2 == 1, left) {
                (false, _) => "│",
                (true, true) => "╰─│  ",
                (true, false) => "  │─╯",
            },
        )
    }));
    lines
}

fn fern(plant: &Plant, stage: Stage) -> Vec<Line<'static>> {
    let (rows, wide): (&[&str], &str) = match stage {
        Stage::Seed | Stage::Sprout => (&["╲│╱"], ""),
        Stage::Young => (&["╲│╱", "╲╲│╱╱"], ""),
        Stage::Mature => (&["╲│╱", "╲╲│╱╱"], "╲╲│╱╱"),
        Stage::Blooming => (&["╲│╱", "╲╲│╱╱", "╲╲╲│╱╱╱"], "╲╲╲│╱╱╱"),
    };
    let mut lines: Vec<_> = rows.iter().map(|row| leaves(plant, row)).collect();
    if !wide.is_empty() {
        let extra = 1 + plant.traits().extra_height;
        lines.extend((0..extra).map(|_| leaves(plant, wide)));
        lines.push(leaves(plant, "│"));
    }
    lines
}

fn cactus(plant: &Plant, stage: Stage) -> Vec<Line<'static>> {
    let rows: &[&str] = match stage {
        Stage::Seed | Stage::Sprout => &["▟█▙"],
        Stage::Young => &["▟█▙", "███"],
        Stage::Mature | Stage::Blooming => &["▟█▙", "█ ███ █", "▀▀███▀▀"],
    };
    // A thirsty cactus keeps its shape but loses its plumpness.
    let body = |row: &str| {
        let text = if plant.is_thirsty() {
            row.replace('█', "▒")
        } else {
            row.to_string()
        };
        Line::from(text).fg(leaf_color(plant))
    };

    let mut lines = Vec::new();
    if stage == Stage::Blooming {
        lines.push(Line::from("*").fg(petal_color(plant.species)).bold());
    }
    lines.extend(rows.iter().map(|row| body(row)));
    if matches!(stage, Stage::Mature | Stage::Blooming) {
        let extra = 1 + plant.traits().extra_height;
        lines.extend((0..extra).map(|_| body("███")));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Healthy ages for each stage of the slowest and fastest species alike.
    fn at_every_stage(species: Species, seed: u64) -> Vec<Plant> {
        let mut plants: Vec<Plant> = Vec::new();
        for hour in 0..200 {
            let mut plant = Plant::new(species, seed);
            plant.age_secs = f64::from(hour) * 3600.0;
            if plants.last().is_none_or(|p| p.stage() != plant.stage()) {
                plants.push(plant);
            }
        }
        assert_eq!(plants.len(), 5);
        plants
    }

    #[test]
    fn every_stage_looks_different() {
        for species in Species::ALL {
            let shapes: Vec<_> = at_every_stage(species, 1).iter().map(plant_lines).collect();
            for pair in shapes.windows(2) {
                assert_ne!(pair[0], pair[1], "{species:?}");
            }
        }
    }

    #[test]
    fn thirst_changes_the_shape_not_just_the_color() {
        let text = |plant: &Plant| -> Vec<String> {
            plant_lines(plant).iter().map(Line::to_string).collect()
        };
        for species in Species::ALL {
            for mut plant in at_every_stage(species, 1).into_iter().skip(1) {
                let healthy = text(&plant);
                plant.moisture = 0.0;
                assert_ne!(healthy, text(&plant), "{species:?} {:?}", plant.stage());
            }
        }
    }

    #[test]
    fn rows_have_odd_widths_that_fit_a_spot() {
        for species in Species::ALL {
            for seed in 0..10 {
                for mut plant in at_every_stage(species, seed) {
                    for moisture in [1.0, 0.0] {
                        plant.moisture = moisture;
                        for line in plant_lines(&plant) {
                            let width = line.width();
                            assert!(width % 2 == 1 && width <= 7, "{species:?}: {line}");
                        }
                    }
                }
            }
        }
    }
}
