//! What a plant inherits.
//!
//! Stems grow from an L-system: a bud is replaced again and again by a bit of stem
//! and a new bud. The seed picks the replacements, so every plant gets its own shape
//! and always keeps it. Crossing two plants mixes their genes into a new variety.

use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::{
    color::{Rgb, mix},
    plant::{Plant, Species},
};

const BUD: char = 'B';
/// How often a crossed plant gets a color neither parent has.
const MUTATION_CHANCE: f64 = 0.2;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Genes {
    /// The full-grown stem from the root up, one symbol per row.
    pub stem: String,
    /// The species whose flowers it has, and which kind of them.
    pub flower: Species,
    pub head: usize,
    pub leaf: Rgb,
    pub petal: Rgb,
    pub left_arm: Option<Arm>,
    pub right_arm: Option<Arm>,
    /// 1 for a plant from an ordinary seed, and one more for each crossing.
    pub generation: u32,
}

/// The arm of a cactus. Other plants carry it without showing it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Arm {
    /// Rows between the ground and the arm.
    pub base: usize,
    pub length: usize,
}

impl Genes {
    /// The genes of a plant from an ordinary seed.
    pub fn from_seed(species: Species, seed: u64) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let rounds = match species {
            Species::Sunflower => rng.random_range(3..=4),
            Species::Fern => rng.random_range(3..=5),
            Species::Moonflower => rng.random_range(3..=4),
            Species::Cactus | Species::Tulip | Species::Bonsai => rng.random_range(2..=3),
        };
        let stem = grow(species, rounds, &mut rng);
        let head = rng.random_range(0..3);

        let leaves: [Rgb; 3] = match species {
            Species::Sunflower => [(70, 170, 60), (95, 175, 55), (55, 155, 80)],
            Species::Fern => [(50, 180, 100), (85, 185, 80), (40, 165, 125)],
            Species::Cactus => [(60, 155, 90), (90, 160, 85), (55, 145, 120)],
            Species::Tulip => [(95, 185, 90), (75, 170, 105), (120, 185, 80)],
            Species::Moonflower => [(80, 150, 140), (95, 160, 120), (85, 140, 165)],
            Species::Bonsai => [(75, 160, 75), (110, 165, 65), (60, 145, 100)],
        };
        let petals: [Rgb; 4] = match species {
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
        };

        let leaf = leaves[rng.random_range(0..leaves.len())];
        let petal = petals[rng.random_range(0..petals.len())];
        let mut arm = |chance| {
            let base = rng.random_range(1..=2);
            let length = rng.random_range(1..=3);
            rng.random_bool(chance).then_some(Arm { base, length })
        };
        Self {
            stem,
            flower: species,
            head,
            leaf,
            petal,
            left_arm: arm(0.85),
            right_arm: arm(0.85),
            generation: 1,
        }
    }
}

/// Makes a seed from two plants. It grows the body of one of them, and everything
/// else can come from either. The same seed number always gives the same child.
pub fn cross(a: &Plant, b: &Plant, seed: u64) -> Plant {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let (mother, father) = if rng.random_bool(0.5) { (a, b) } else { (b, a) };
    let (from_mother, from_father) = (mother.genes(), father.genes());
    let same_species = mother.species == father.species;

    // Stems only fit together within a species: roots from one, top from the other.
    let stem = if same_species {
        splice(&from_mother.stem, &from_father.stem)
    } else {
        from_mother.stem.clone()
    };
    // Plants of different species show it by wearing the other one's flower.
    let flower = if from_mother.flower == mother.species || rng.random_bool(0.5) {
        &from_father
    } else {
        &from_mother
    };
    let arms = if same_species && rng.random_bool(0.5) {
        &from_father
    } else {
        &from_mother
    };

    let mut petal = blend(from_mother.petal, from_father.petal, &mut rng);
    if rng.random_bool(MUTATION_CHANCE) {
        let (r, g, b) = petal;
        petal = if rng.random_bool(0.5) {
            (g, b, r)
        } else {
            (b, r, g)
        };
    }
    let genes = Genes {
        stem,
        flower: flower.flower,
        head: flower.head,
        leaf: blend(from_mother.leaf, from_father.leaf, &mut rng),
        petal,
        left_arm: arms.left_arm,
        right_arm: arms.right_arm,
        generation: from_mother
            .generation
            .max(from_father.generation)
            .saturating_add(1),
    };
    Plant {
        genes: Some(genes),
        ..Plant::new(mother.species, seed)
    }
}

/// The lower half of one stem with the upper half of another.
fn splice(lower: &str, upper: &str) -> String {
    let half = |stem: &str| stem.chars().count().div_ceil(2);
    let upper_half = upper.chars().skip(half(upper));
    lower.chars().take(half(lower)).chain(upper_half).collect()
}

/// One color, the other, or something in between.
fn blend(a: Rgb, b: Rgb, rng: &mut ChaCha8Rng) -> Rgb {
    let amounts = [0.0, 0.35, 0.5, 0.65, 1.0];
    mix(a, b, amounts[rng.random_range(0..amounts.len())])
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_is_repeatable_and_makes_siblings_differ() {
        let a = Plant::new(Species::Sunflower, 1);
        let b = Plant::new(Species::Tulip, 2);
        assert_eq!(cross(&a, &b, 5), cross(&a, &b, 5));
        let mut children: Vec<_> = Vec::new();
        for seed in 0..40 {
            let child = cross(&a, &b, seed).genes();
            if !children.contains(&child) {
                children.push(child);
            }
        }
        assert!(children.len() > 10, "only {}", children.len());
    }

    #[test]
    fn a_child_is_a_new_seed_with_genes_from_both_parents() {
        for a in Species::ALL {
            for b in Species::ALL {
                for seed in 0..30 {
                    let (a, b) = (Plant::new(a, 1), Plant::new(b, 2));
                    let child = cross(&a, &b, seed);
                    let genes = child.genes();
                    assert_eq!((child.age_secs, child.moisture), (0.0, 1.0));
                    assert_eq!(genes.generation, 2);
                    // One parent gives the body and the other the flower.
                    let pair = (child.species, genes.flower);
                    let expected = [(a.species, b.species), (b.species, a.species)];
                    assert!(expected.contains(&pair));
                }
            }
        }
    }

    #[test]
    fn traits_can_be_passed_on_for_many_generations() {
        let mut a = Plant::new(Species::Sunflower, 1);
        let mut b = Plant::new(Species::Cactus, 2);
        for seed in 0..200 {
            let child = cross(&a, &b, seed);
            assert!((1..=10).contains(&child.genes().stem.len()));
            a = std::mem::replace(&mut b, child);
        }
        assert!(b.genes().generation > 50);
    }

    #[test]
    fn genes_survive_saving() {
        let child = cross(
            &Plant::new(Species::Fern, 1),
            &Plant::new(Species::Moonflower, 2),
            3,
        );
        let text = serde_json::to_string(&child).unwrap();
        assert_eq!(serde_json::from_str::<Plant>(&text).unwrap(), child);
        // Ordinary plants don't store what follows from their seed.
        let plain = serde_json::to_string(&Plant::new(Species::Fern, 1)).unwrap();
        assert!(!plain.contains("genes"));
    }
}
