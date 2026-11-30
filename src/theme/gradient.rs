//! [`Gradient`]: the gradients of the design system. UI code picks one by name
//! (`theme.gradient(Gradient::Hero)`) and never writes stops itself (`tests/design_tokens.rs`).
//!
//! gpui draws two-stop linear gradients; both stops are tokens derived from the palette
//! (`derive::gradients`) and are interpolated in Oklab. Where the two stops of a palette
//! coincide there is nothing to blend, and the fill is the plain color.

use crate::theme::ThemeTokens;
use gpui_kit::{linear_color_stop, linear_gradient, solid_background, Background, ColorSpace, Rgba};

/// Directions (degrees clockwise from "to top").
const TO_RIGHT: f32 = 90.0;
const TO_BOTTOM_RIGHT: f32 = 135.0;
const TO_BOTTOM: f32 = 180.0;

/// A gradient of the design system.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gradient {
    /// Accent into the second accent: progress fills and brand accents (no text on it).
    Brand,
    /// A tinted surface behind a page header or the splash.
    Hero,
    /// The livelier tint behind an illustration (no text on it).
    Backdrop,
    /// Success into info: something finished (no text on it).
    Success,
    /// Agent into gold: growth and streaks (no text on it).
    Journey,
    /// The faint sheen of a raised card.
    Sheen,
}

impl Gradient {
    pub const ALL: [Self; 6] = [Self::Brand, Self::Hero, Self::Backdrop, Self::Success, Self::Journey, Self::Sheen];

    /// The two stops in `theme`.
    pub fn stops(self, theme: &ThemeTokens) -> (Rgba, Rgba) {
        match self {
            Self::Brand => (theme.gradient_brand_from, theme.gradient_brand_to),
            Self::Hero => (theme.gradient_hero_from, theme.gradient_hero_to),
            Self::Backdrop => (theme.gradient_backdrop_from, theme.gradient_backdrop_to),
            Self::Success => (theme.gradient_success_from, theme.gradient_success_to),
            Self::Journey => (theme.gradient_journey_from, theme.gradient_journey_to),
            Self::Sheen => (theme.gradient_sheen_from, theme.gradient_sheen_to),
        }
    }

    const fn angle(self) -> f32 {
        match self {
            Self::Brand | Self::Success | Self::Journey => TO_RIGHT,
            Self::Hero | Self::Backdrop => TO_BOTTOM_RIGHT,
            Self::Sheen => TO_BOTTOM,
        }
    }

    /// Whether text is drawn on it.
    pub const fn carries_text(self) -> bool {
        matches!(self, Self::Hero | Self::Sheen)
    }
}

impl ThemeTokens {
    /// The fill of `gradient` (pass it to `.bg(…)`).
    pub fn gradient(&self, gradient: Gradient) -> Background {
        let (from, to) = gradient.stops(self);
        if from == to {
            return solid_background(from);
        }
        linear_gradient(gradient.angle(), linear_color_stop(from, 0.0), linear_color_stop(to, 1.0)).color_space(ColorSpace::Oklab)
    }
}

#[cfg(test)]
mod tests;
