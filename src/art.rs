//! What each plant looks like.

use ratatui::style::Color;

use crate::{
    color::color,
    genes::Genes,
    plant::{Plant, Species, Stage},
};

/// Every plant is this wide, with its stem in the middle column.
pub const WIDTH: usize = 7;

/// One line of a plant. `None` lets the sky show through.
pub type Row = [Option<(char, Color)>; WIDTH];

const SEED: Color = Color::Rgb(230, 200, 150);
const DRY: Color = Color::Rgb(165, 140, 70);

/// A plant's genes with the colors they show right now.
struct Look {
    genes: Genes,
    leaf: Color,
    petal: Color,
}

impl Look {
    fn of(plant: &Plant) -> Self {
        let genes = plant.genes();
        Self {
            leaf: if plant.is_thirsty() {
                DRY
            } else {
                color(genes.leaf)
            },
            petal: color(genes.petal),
            genes,
        }
    }

    /// Which of the three kinds of flower it has.
    fn head(&self) -> usize {
        self.genes.head % 3
    }

    /// The part of the stem that has grown so far, from the root up.
    fn grown(&self, plant: &Plant) -> Vec<char> {
        let full = self.genes.stem.chars().count().saturating_sub(1);
        let rows = 1 + (plant.maturity() * full as f64) as usize;
        self.genes.stem.chars().take(rows).collect()
    }
}

/// The plant from top to bottom.
pub fn plant_rows(plant: &Plant) -> Vec<Row> {
    let stage = plant.stage();
    if stage == Stage::Seed {
        return vec![row("•", SEED)];
    }
    let look = Look::of(plant);
    match plant.species {
        Species::Cactus => cactus(plant, stage, &look),
        _ if stage == Stage::Sprout => vec![leaves(plant, "╲│╱", &look)],
        Species::Fern => fern(plant, stage, &look),
        Species::Bonsai => bonsai(plant, stage, &look),
        Species::Sunflower | Species::Tulip | Species::Moonflower => flower(plant, stage, &look),
    }
}

/// Centers text in a row. Spaces are see-through.
fn row(text: &str, color: Color) -> Row {
    let mut row = [None; WIDTH];
    let start = (WIDTH - text.chars().count()) / 2;
    for (cell, symbol) in row[start..].iter_mut().zip(text.chars()) {
        *cell = (symbol != ' ').then_some((symbol, color));
    }
    row
}

/// Leaves that point up on a healthy plant hang down on a thirsty one.
fn leaves(plant: &Plant, text: &str, look: &Look) -> Row {
    if !plant.is_thirsty() {
        return row(text, look.leaf);
    }
    let hanging: String = text
        .chars()
        .map(|c| match c {
            '╲' => '╱',
            '╱' => '╲',
            '╰' => '╭',
            '╯' => '╮',
            other => other,
        })
        .collect();
    row(&hanging, look.leaf)
}

/// The bud, a drooping bud, a drooping flower, and three kinds of open flower.
type Heads = (
    &'static str,
    &'static str,
    &'static str,
    [&'static [&'static str]; 3],
);
const SUNFLOWER: Heads = (
    "(●)",
    "(●)",
    "(@)",
    [
        &["╲ │ ╱", "──(@)──", "╱ │ ╲"],
        &["╲│╱", "──@──", "╱│╲"],
        &["╲╲│╱╱", "══(@)══", "╱╱│╲╲"],
    ],
);
const TULIP: Heads = (
    "(^)",
    "(v)",
    "▟█▙",
    [&["▚▲▞", "▜█▛"], &["▙▲▟", "▜█▛"], &["▙█▟", "▝█▘"]],
);
const MOONFLOWER: Heads = (
    "(·)",
    "(·)",
    "(○)",
    [
        &["╭╲│╱╮", "─(○)─", "╰╱│╲╯"],
        &["* │ *", "─(○)─", "* │ *"],
        &["·╲│╱·", "═(○)═", "·╱│╲·"],
    ],
);
const CACTUS_FLOWER: Heads = ("(•)", "(•)", "***", [&["*"], &["* *"], &["***"]]);
const FIDDLEHEAD: Heads = ("(~)", "(~)", "(§)", [&["╭│╮"], &["╭╮│╭╮"], &["╭╲│╱╮"]]);
const BLOSSOM: Heads = ("(•)", "(•)", "▟*▙", [&["▟*▙"], &["*▟█▙*"], &["*▟*▙*"]]);

fn heads_of(species: Species) -> Heads {
    match species {
        Species::Sunflower => SUNFLOWER,
        Species::Tulip => TULIP,
        Species::Moonflower => MOONFLOWER,
        Species::Cactus => CACTUS_FLOWER,
        Species::Fern => FIDDLEHEAD,
        Species::Bonsai => BLOSSOM,
    }
}

/// The open flower a plant carries, from top to bottom.
fn open_flower(look: &Look) -> Vec<Row> {
    let (.., kinds) = heads_of(look.genes.flower);
    kinds[look.head()]
        .iter()
        .map(|text| row(text, look.petal))
        .collect()
}

fn flower(plant: &Plant, stage: Stage, look: &Look) -> Vec<Row> {
    let (bud, drooping_bud, drooping_flower, _) = heads_of(look.genes.flower);
    let mut rows = match (stage, plant.is_thirsty()) {
        (Stage::Mature, false) => vec![row(bud, look.leaf)],
        (Stage::Mature, true) => drooping_head(drooping_bud, look, look.leaf),
        (Stage::Blooming, true) => drooping_head(drooping_flower, look, look.petal),
        (Stage::Blooming, false) => open_flower(look),
        _ => vec![leaves(plant, "╲│╱", look)],
    };
    rows.extend(look.grown(plant).into_iter().rev().map(|symbol| {
        let text = match symbol {
            'L' => "╰─│  ",
            'R' => "  │─╯",
            'P' => "╲│╱",
            _ => "│",
        };
        leaves(plant, text, look)
    }));
    rows
}

/// A thirsty flower bends over and hangs beside its stem.
fn drooping_head(head: &str, look: &Look, color: Color) -> Vec<Row> {
    let mut hanging = row("│", look.leaf);
    for (cell, symbol) in hanging[WIDTH / 2 + 1..].iter_mut().zip(head.chars()) {
        *cell = Some((symbol, color));
    }
    vec![row("   ╭─╮ ", look.leaf), hanging]
}

fn fern(plant: &Plant, stage: Stage, look: &Look) -> Vec<Row> {
    let tip: &[&str] = match stage {
        Stage::Seed | Stage::Sprout | Stage::Young => &["╲│╱"],
        Stage::Mature => &["╲│╱", "╲╲│╱╱"],
        // Full-grown ferns curl at the tip.
        Stage::Blooming => [&["╭│╮", "╲╲│╱╱"], &["╭╮│╭╮", "╲│╱"], &["╲│╱", "╭╲│╱╮"]][look.head()],
    };
    let fronds = look
        .grown(plant)
        .into_iter()
        .rev()
        .map(|symbol| match symbol {
            '1' => "╲╲│╱╱",
            '2' => " ╲╲│╱╱╱",
            '3' => "╲╲╲│╱╱ ",
            '4' => "╲╲╲│╱╱╱",
            _ => "│",
        });
    // A crossed fern carries its flower where the tip would curl.
    let has_flower = stage == Stage::Blooming && look.genes.flower != Species::Fern;
    let (mut rows, tip) = if has_flower {
        (open_flower(look), &["╲╲│╱╱"] as &[&str])
    } else {
        (Vec::new(), tip)
    };
    rows.extend(
        tip.iter()
            .copied()
            .chain(fronds)
            .map(|text| leaves(plant, text, look)),
    );
    rows
}

fn bonsai(plant: &Plant, stage: Stage, look: &Look) -> Vec<Row> {
    let bark = Color::Rgb(135, 95, 65);
    let pot = Color::Rgb(170, 85, 60);
    let blossom = stage == Stage::Blooming;
    // Leaves are `█`, blossoms `*` and the trunk `┃`. Dry leaves thin out.
    let paint = |text: &str| {
        row(text, look.leaf).map(|cell| {
            cell.map(|(symbol, leaf)| match symbol {
                '┃' => (symbol, bark),
                '*' if blossom => (symbol, look.petal),
                '*' | '█' if plant.is_thirsty() => ('▒', leaf),
                '*' => ('█', leaf),
                other => (other, leaf),
            })
        })
    };

    let crown: &[&str] = match stage {
        Stage::Seed | Stage::Sprout | Stage::Young => &["▟█▙"],
        Stage::Mature | Stage::Blooming => [
            &["▟█▙", "▟█*██*▙"],
            &["▟█*█▙", "▜*██▛"],
            &["▟█▙", "▟█*█*█▙"],
        ][look.head()],
    };
    let mut rows: Vec<_> = crown.iter().map(|text| paint(text)).collect();
    rows.extend(look.grown(plant).into_iter().rev().map(|symbol| {
        paint(match symbol {
            'L' => "▄█▄┃   ",
            'R' => "   ┃▄█▄",
            _ => "┃",
        })
    }));
    rows.push(row("▜███▛", pot));
    rows
}

fn cactus(plant: &Plant, stage: Stage, look: &Look) -> Vec<Row> {
    // A thirsty cactus keeps its shape but loses its plumpness.
    let body = if plant.is_thirsty() { '▒' } else { '█' };
    let filled = |symbol| Some((if symbol == '█' { body } else { symbol }, look.leaf));
    let trunk: Row = row("███", look.leaf).map(|cell| cell.and_then(|(c, _)| filled(c)));

    // Build from the ground up, then flip.
    let height = match stage {
        Stage::Seed | Stage::Sprout => 0,
        Stage::Young => look.grown(plant).len(),
        // Even a short cactus visibly grows up.
        Stage::Mature | Stage::Blooming => look.grown(plant).len() + 1,
    };
    let mut rows = vec![trunk; height];
    rows.push(row("▟█▙", look.leaf).map(|cell| cell.and_then(|(c, _)| filled(c))));
    for (arm, elbow, tip) in [(look.genes.left_arm, 1, 0), (look.genes.right_arm, 5, 6)] {
        let Some(arm) = arm else { continue };
        // Arms appear once the trunk has grown past them, and never outgrow it.
        if arm.base >= height {
            continue;
        }
        rows[arm.base][elbow] = filled('▀');
        rows[arm.base][tip] = filled('▀');
        for row in rows.iter_mut().skip(arm.base + 1).take(arm.length) {
            row[tip] = filled('█');
        }
    }
    if stage == Stage::Blooming {
        rows.extend(open_flower(look).into_iter().rev());
    }
    rows.reverse();
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: f64 = 86_400.0;

    fn plant(species: Species, seed: u64, days: f64, moisture: f64) -> Plant {
        let mut plant = Plant::new(species, seed);
        plant.age_secs = days * DAY;
        plant.moisture = moisture;
        plant
    }

    /// One healthy plant for each stage.
    fn at_every_stage(species: Species, seed: u64) -> Vec<Plant> {
        let mut plants: Vec<Plant> = Vec::new();
        for hour in 0..400 {
            let plant = plant(species, seed, f64::from(hour) / 24.0, 1.0);
            if plants.last().is_none_or(|p| p.stage() != plant.stage()) {
                plants.push(plant);
            }
        }
        assert_eq!(plants.len(), 5);
        plants
    }

    /// The same checks as for ordinary plants, for every pair of species.
    fn crossed(seed: u64) -> impl Iterator<Item = Plant> {
        let pairs = Species::ALL
            .into_iter()
            .flat_map(|a| Species::ALL.map(|b| (a, b)));
        pairs.map(move |(a, b)| {
            crate::genes::cross(&Plant::new(a, seed), &Plant::new(b, seed + 100), seed + 200)
        })
    }

    #[test]
    fn crossed_plants_grow_and_droop_like_others() {
        for seed in 0..12 {
            for child in crossed(seed) {
                let at = |days: f64, moisture: f64| {
                    let mut plant = child.clone();
                    plant.age_secs = days * DAY;
                    plant.moisture = moisture;
                    plant
                };
                let mut last = (at(0.0, 1.0).stage(), text(&at(0.0, 1.0)));
                for step in 1..160 {
                    let plant = at(f64::from(step) / 10.0, 1.0);
                    let now = (plant.stage(), text(&plant));
                    assert!(now.1.len() >= last.1.len(), "shrank: {child:?}");
                    assert!(now.1.len() <= 14, "too tall: {child:?}");
                    if now.0 != last.0 {
                        assert_ne!(now.1, last.1, "{child:?} {:?}", now.0);
                    }
                    let dry = text(&at(f64::from(step) / 10.0, 0.0));
                    assert!(now.0 == Stage::Seed || dry != now.1, "{child:?}");
                    last = now;
                }
            }
        }
    }

    #[test]
    fn crossed_flowers_show_on_every_body() {
        for seed in 0..12 {
            for mut child in crossed(seed) {
                child.age_secs = 60.0 * DAY;
                // A bonsai keeps its crown and only takes the color.
                let petal = color(child.genes().petal);
                let shown = plant_rows(&child)
                    .iter()
                    .flatten()
                    .flatten()
                    .any(|(_, color)| *color == petal);
                let plain_fern =
                    child.species == Species::Fern && child.genes().flower == Species::Fern;
                assert!(shown || plain_fern, "{child:?}");
            }
        }
    }

    fn text(plant: &Plant) -> Vec<String> {
        plant_rows(plant)
            .iter()
            .map(|row| row.iter().map(|c| c.map_or(' ', |(c, _)| c)).collect())
            .collect()
    }

    #[test]
    fn every_stage_looks_different() {
        for species in Species::ALL {
            for seed in 0..50 {
                let shapes: Vec<_> = at_every_stage(species, seed).iter().map(text).collect();
                for pair in shapes.windows(2) {
                    assert_ne!(pair[0], pair[1], "{species:?} {seed}");
                }
            }
        }
    }

    #[test]
    fn a_plant_keeps_its_look_and_others_look_different() {
        for species in Species::ALL {
            let look = |seed| plant_rows(&plant(species, seed, 30.0, 1.0));
            assert_eq!(look(7), look(7));
            let mut looks = Vec::new();
            for seed in 0..40 {
                let look = look(seed);
                if !looks.contains(&look) {
                    looks.push(look);
                }
            }
            assert!(looks.len() >= 34, "{species:?}: only {}", looks.len());
        }
    }

    #[test]
    fn plants_only_ever_get_taller() {
        for species in Species::ALL {
            for seed in 0..30 {
                let heights: Vec<_> = (0..700)
                    .map(|step| plant_rows(&plant(species, seed, f64::from(step) / 50.0, 1.0)))
                    .map(|rows| rows.len())
                    .collect();
                assert!(heights.is_sorted(), "{species:?} {seed}: {heights:?}");
                assert!(*heights.last().unwrap() <= 13, "{species:?} {seed}");
            }
        }
    }

    #[test]
    fn thirst_changes_the_shape_not_just_the_color() {
        for species in Species::ALL {
            for seed in 0..50 {
                for mut plant in at_every_stage(species, seed).into_iter().skip(1) {
                    let healthy = text(&plant);
                    plant.moisture = 0.0;
                    assert_ne!(healthy, text(&plant), "{species:?} {:?}", plant.stage());
                }
            }
        }
    }
}
