//! What each plant looks like.
//!
//! Stems grow from an L-system: a bud is replaced again and again by a bit of stem
//! and a new bud. The plant's seed picks the replacements, so every plant gets its
//! own shape and always keeps it.

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use ratatui::style::Color;

use crate::plant::{Plant, Species, Stage};

/// Every plant is this wide, with its stem in the middle column.
pub const WIDTH: usize = 7;

/// One line of a plant. `None` lets the sky show through.
pub type Row = [Option<(char, Color)>; WIDTH];

const SEED: Color = Color::Rgb(230, 200, 150);
const DRY: Color = Color::Rgb(165, 140, 70);
const BUD: char = 'B';

/// The look a plant was born with.
struct Genes {
    /// The full-grown stem from the root up, one symbol per row.
    stem: String,
    head: usize,
    leaf: Color,
    petal: Color,
    left_arm: Option<Arm>,
    right_arm: Option<Arm>,
}

#[derive(Clone, Copy)]
struct Arm {
    /// Rows between the ground and the arm.
    base: usize,
    length: usize,
}

impl Genes {
    fn of(plant: &Plant) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(plant.seed);
        let rounds = match plant.species {
            Species::Sunflower => rng.random_range(3..=4),
            Species::Fern => rng.random_range(3..=5),
            Species::Moonflower => rng.random_range(3..=4),
            Species::Cactus | Species::Tulip | Species::Bonsai => rng.random_range(2..=3),
        };
        let stem = grow(plant.species, rounds, &mut rng);
        let head = rng.random_range(0..3);

        let leaves: [Color; 3] = match plant.species {
            Species::Sunflower => [(70, 170, 60), (95, 175, 55), (55, 155, 80)],
            Species::Fern => [(50, 180, 100), (85, 185, 80), (40, 165, 125)],
            Species::Cactus => [(60, 155, 90), (90, 160, 85), (55, 145, 120)],
            Species::Tulip => [(95, 185, 90), (75, 170, 105), (120, 185, 80)],
            Species::Moonflower => [(80, 150, 140), (95, 160, 120), (85, 140, 165)],
            Species::Bonsai => [(75, 160, 75), (110, 165, 65), (60, 145, 100)],
        }
        .map(crate::color::color);
        let petals: [Color; 4] = match plant.species {
            Species::Sunflower => [
                (255, 205, 40),
                (255, 165, 45),
                (255, 230, 110),
                (240, 125, 60),
            ],
            Species::Tulip => [
                (245, 80, 110),
                (255, 160, 205),
                (190, 120, 245),
                (255, 210, 90),
            ],
            Species::Moonflower => [
                (225, 230, 255),
                (190, 205, 255),
                (220, 190, 255),
                (190, 245, 245),
            ],
            Species::Cactus | Species::Fern | Species::Bonsai => [
                (255, 130, 190),
                (255, 220, 100),
                (250, 240, 240),
                (255, 140, 100),
            ],
        }
        .map(crate::color::color);

        let leaf = leaves[rng.random_range(0..leaves.len())];
        let petal = petals[rng.random_range(0..petals.len())];
        let mut arm = |chance| {
            let base = rng.random_range(1..=2);
            let length = rng.random_range(1..=3);
            rng.random_bool(chance).then_some(Arm { base, length })
        };
        Self {
            stem,
            head,
            leaf: if plant.is_thirsty() { DRY } else { leaf },
            petal,
            left_arm: arm(0.85),
            right_arm: arm(0.85),
        }
    }

    /// The part of the stem that has grown so far, from the root up.
    fn grown(&self, plant: &Plant) -> impl DoubleEndedIterator<Item = char> {
        let full = self.stem.len();
        let rows = 1 + (plant.maturity() * (full - 1) as f64) as usize;
        self.stem[..rows].chars()
    }
}

/// Runs the L-system. The symbols are `S` for bare stem, `L` and `R` for a leaf on
/// one side, `P` for a pair of leaves, and `1` to `4` for the fronds of a fern.
fn grow(species: Species, rounds: u32, rng: &mut ChaCha8Rng) -> String {
    let start = match species {
        Species::Tulip => "PB",
        _ => "SB",
    };
    let choices: &[&str] = match species {
        Species::Sunflower => &["LSB", "RSB", "SB", "LRB"],
        Species::Tulip => &["SB", "SSB", "LB", "RB"],
        Species::Fern => &["1B", "2B", "3B", "4B"],
        Species::Cactus => &["SB", "SSB"],
        Species::Moonflower => &["LB", "RB", "SB", "LRB"],
        Species::Bonsai => &["LB", "RB", "SB"],
    };
    rewrite(start.to_string(), choices, rounds, rng).replace(BUD, "")
}

fn rewrite(plant: String, choices: &[&str], rounds: u32, rng: &mut ChaCha8Rng) -> String {
    if rounds == 0 {
        return plant;
    }
    let next = plant
        .chars()
        .map(|symbol| match symbol {
            BUD => choices[rng.random_range(0..choices.len())].to_string(),
            other => other.to_string(),
        })
        .collect();
    rewrite(next, choices, rounds - 1, rng)
}

/// The plant from top to bottom.
pub fn plant_rows(plant: &Plant) -> Vec<Row> {
    let stage = plant.stage();
    if stage == Stage::Seed {
        return vec![row("•", SEED)];
    }
    let genes = Genes::of(plant);
    match plant.species {
        Species::Cactus => cactus(plant, stage, &genes),
        _ if stage == Stage::Sprout => vec![leaves(plant, "╲│╱", &genes)],
        Species::Fern => fern(plant, stage, &genes),
        Species::Bonsai => bonsai(plant, stage, &genes),
        Species::Sunflower | Species::Tulip | Species::Moonflower => flower(plant, stage, &genes),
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
fn leaves(plant: &Plant, text: &str, genes: &Genes) -> Row {
    if !plant.is_thirsty() {
        return row(text, genes.leaf);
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
    row(&hanging, genes.leaf)
}

fn flower(plant: &Plant, stage: Stage, genes: &Genes) -> Vec<Row> {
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
    let (bud, drooping_bud, drooping_flower, flowers) = match plant.species {
        Species::Tulip => TULIP,
        Species::Moonflower => MOONFLOWER,
        _ => SUNFLOWER,
    };
    let mut rows = match (stage, plant.is_thirsty()) {
        (Stage::Mature, false) => vec![row(bud, genes.leaf)],
        (Stage::Mature, true) => drooping_head(drooping_bud, genes, genes.leaf),
        (Stage::Blooming, true) => drooping_head(drooping_flower, genes, genes.petal),
        (Stage::Blooming, false) => flowers[genes.head]
            .iter()
            .map(|text| row(text, genes.petal))
            .collect(),
        _ => vec![leaves(plant, "╲│╱", genes)],
    };
    rows.extend(genes.grown(plant).rev().map(|symbol| {
        let text = match symbol {
            'L' => "╰─│  ",
            'R' => "  │─╯",
            'P' => "╲│╱",
            _ => "│",
        };
        leaves(plant, text, genes)
    }));
    rows
}

/// A thirsty flower bends over and hangs beside its stem.
fn drooping_head(head: &str, genes: &Genes, color: Color) -> Vec<Row> {
    let mut hanging = row("│", genes.leaf);
    for (cell, symbol) in hanging[WIDTH / 2 + 1..].iter_mut().zip(head.chars()) {
        *cell = Some((symbol, color));
    }
    vec![row("   ╭─╮ ", genes.leaf), hanging]
}

fn fern(plant: &Plant, stage: Stage, genes: &Genes) -> Vec<Row> {
    let tip: &[&str] = match stage {
        Stage::Seed | Stage::Sprout | Stage::Young => &["╲│╱"],
        Stage::Mature => &["╲│╱", "╲╲│╱╱"],
        // Full-grown ferns curl at the tip.
        Stage::Blooming => [&["╭│╮", "╲╲│╱╱"], &["╭╮│╭╮", "╲│╱"], &["╲│╱", "╭╲│╱╮"]][genes.head],
    };
    let fronds = genes.grown(plant).rev().map(|symbol| match symbol {
        '1' => "╲╲│╱╱",
        '2' => " ╲╲│╱╱╱",
        '3' => "╲╲╲│╱╱ ",
        '4' => "╲╲╲│╱╱╱",
        _ => "│",
    });
    tip.iter()
        .copied()
        .chain(fronds)
        .map(|text| leaves(plant, text, genes))
        .collect()
}

fn bonsai(plant: &Plant, stage: Stage, genes: &Genes) -> Vec<Row> {
    let bark = Color::Rgb(135, 95, 65);
    let pot = Color::Rgb(170, 85, 60);
    let blossom = stage == Stage::Blooming;
    // Leaves are `█`, blossoms `*` and the trunk `┃`. Dry leaves thin out.
    let paint = |text: &str| {
        row(text, genes.leaf).map(|cell| {
            cell.map(|(symbol, leaf)| match symbol {
                '┃' => (symbol, bark),
                '*' if blossom => (symbol, genes.petal),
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
        ][genes.head],
    };
    let mut rows: Vec<_> = crown.iter().map(|text| paint(text)).collect();
    rows.extend(genes.grown(plant).rev().map(|symbol| {
        paint(match symbol {
            'L' => "▄█▄┃   ",
            'R' => "   ┃▄█▄",
            _ => "┃",
        })
    }));
    rows.push(row("▜███▛", pot));
    rows
}

fn cactus(plant: &Plant, stage: Stage, genes: &Genes) -> Vec<Row> {
    // A thirsty cactus keeps its shape but loses its plumpness.
    let body = if plant.is_thirsty() { '▒' } else { '█' };
    let filled = |symbol| Some((if symbol == '█' { body } else { symbol }, genes.leaf));
    let trunk: Row = row("███", genes.leaf).map(|cell| cell.and_then(|(c, _)| filled(c)));

    // Build from the ground up, then flip.
    let height = match stage {
        Stage::Seed | Stage::Sprout => 0,
        Stage::Young => genes.grown(plant).count(),
        // Even a short cactus visibly grows up.
        Stage::Mature | Stage::Blooming => genes.grown(plant).count() + 1,
    };
    let mut rows = vec![trunk; height];
    rows.push(row("▟█▙", genes.leaf).map(|cell| cell.and_then(|(c, _)| filled(c))));
    for (arm, elbow, tip) in [(genes.left_arm, 1, 0), (genes.right_arm, 5, 6)] {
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
        let flower = [" * ", "* *", "***"][genes.head];
        rows.push(row(flower, genes.petal));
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
