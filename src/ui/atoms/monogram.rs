//! Letter avatars that tell profiles apart (U-61): a profile without a picture shows its initial
//! on a hue picked from its id, so the same profile always wears the same colour and two
//! profiles side by side rarely match.
//!
//! The hues are the theme's six tints, whose fills are derived to keep primary text at WCAG AA
//! in every palette, light and dark (`theme::tint` tests), so the initial stays readable.

use crate::domain::post::Tint;
use crate::theme::{tint_colors, ThemeTokens};
use gpui_kit::*;

/// FNV-1a offset basis and prime: a stable hash (std's may change between Rust releases).
const FNV_OFFSET: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;

/// The tint a monogram for `seed` (a profile id) wears; the same seed always gets the same one.
pub fn monogram_tint(seed: &str) -> Tint {
    let hash = seed.bytes().fold(FNV_OFFSET, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(FNV_PRIME));
    Tint::ALL[hash as usize % Tint::ALL.len()]
}

/// A round `initial` badge of `size` on the hue of `seed`, ringed in the hue's stronger shade.
pub fn render_monogram(initial: &str, seed: &str, size: Pixels, font_size: Pixels, theme: &ThemeTokens) -> Div {
    let colors = tint_colors(monogram_tint(seed), theme);
    div()
        .w(size)
        .h(size)
        .flex_shrink_0()
        .rounded(theme.radius_full)
        .bg(colors.background)
        .border(theme.border_width_threadline)
        .border_color(colors.border)
        .text_size(font_size)
        .font_weight(FontWeight::BOLD)
        .text_color(theme.text_primary)
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .child(initial.to_string())
}

#[cfg(test)]
mod tests;
