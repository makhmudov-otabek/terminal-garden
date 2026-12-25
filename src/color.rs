//! Blending colors, and the themes that recolor the whole picture.

use ratatui::style::Color;
use serde::{Deserialize, Serialize};

pub type Rgb = (u8, u8, u8);

/// Blends two colors: 0 gives `a`, 1 gives `b`.
pub fn mix(a: Rgb, b: Rgb, amount: f64) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    let part = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * amount).round() as u8;
    (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2))
}

pub fn color((r, g, b): Rgb) -> Color {
    Color::Rgb(r, g, b)
}

fn brightness((r, g, b): Rgb) -> f64 {
    0.3 * f64::from(r) + 0.59 * f64::from(g) + 0.11 * f64::from(b)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Natural,
    Vivid,
    Pastel,
    Sepia,
}

impl Theme {
    pub fn next(self) -> Self {
        match self {
            Theme::Natural => Theme::Vivid,
            Theme::Vivid => Theme::Pastel,
            Theme::Pastel => Theme::Sepia,
            Theme::Sepia => Theme::Natural,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Theme::Natural => "natural",
            Theme::Vivid => "vivid",
            Theme::Pastel => "pastel",
            Theme::Sepia => "sepia",
        }
    }

    /// Recolors one color. Named colors belong to the terminal and stay as they are.
    pub fn apply(self, original: Color) -> Color {
        let Color::Rgb(r, g, b) = original else {
            return original;
        };
        let rgb = (r, g, b);
        color(match self {
            Theme::Natural => rgb,
            Theme::Vivid => {
                // Push every channel away from gray.
                let gray = brightness(rgb);
                let push = |c: u8| (gray + (f64::from(c) - gray) * 1.6).clamp(0.0, 255.0) as u8;
                (push(r), push(g), push(b))
            }
            Theme::Pastel => mix(rgb, (255, 225, 240), 0.22),
            Theme::Sepia => {
                // Extra contrast makes up for the colors that are lost.
                let light = brightness(rgb) / 255.0 * 1.4 - 0.15;
                mix(rgb, mix((38, 22, 12), (255, 228, 180), light), 0.8)
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_reaches_both_ends() {
        let (a, b) = ((0, 100, 200), (100, 0, 250));
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.5), (50, 50, 225));
        assert_eq!(mix(a, b, 7.0), b);
    }

    #[test]
    fn themes_cycle_and_all_look_different() {
        let mut theme = Theme::Natural;
        let mut seen = Vec::new();
        loop {
            let green = theme.apply(Color::Rgb(70, 160, 60));
            assert!(!seen.contains(&green), "{theme:?}");
            seen.push(green);
            assert_eq!(theme.apply(Color::Green), Color::Green);
            theme = theme.next();
            if theme == Theme::Natural {
                break;
            }
        }
        assert_eq!(seen.len(), 4);
    }
}
