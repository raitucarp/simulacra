//! The two stops of every gradient token (`crate::theme::Gradient`), mixed in Oklab from the
//! palette.
//!
//! Brand, success and journey are fills without text on them (progress, accents), and so is the
//! backdrop of an illustration. Hero and sheen sit behind text: a stop that would leave primary,
//! secondary or muted text below WCAG AA is moved back toward its plain surface until it
//! passes, like the tinted post containers.

use crate::theme::color::{ensure_contrast, mix_oklab, AA_TEXT_CONTRAST};
use crate::theme::palette::ThemePalette;
use crate::theme::ThemeTokens;
use gpui_kit::Rgba;

/// How far the second stop of an accent gradient moves toward its partner hue.
const ACCENT_SHIFT: f32 = 0.75;
/// How far the hero's stops move from the card surface toward the accents, per mode.
const DARK_HERO: (f32, f32) = (0.26, 0.12);
const LIGHT_HERO: (f32, f32) = (0.18, 0.08);
/// The same for the backdrop of an illustration.
const DARK_BACKDROP: (f32, f32) = (0.46, 0.26);
const LIGHT_BACKDROP: (f32, f32) = (0.28, 0.16);
/// How far the sheen's first stop moves from the elevated surface toward the accent.
const SHEEN_TINT: f32 = 0.07;
/// Contrast headroom over AA, so rounding the stops to 8-bit channels cannot drop below it.
const QUANTIZE_HEADROOM: f32 = 0.05;

/// Every gradient's stops. Runs after the text colors, which the surfaces keep readable.
pub(super) fn apply_gradients(t: &mut ThemeTokens, palette: &ThemePalette) {
    let c = &palette.colors;
    let text = [t.text_primary, t.text_secondary, t.text_muted];
    let surface = |base: Rgba, hue: Rgba, amount: f32| ensure_contrast(mix_oklab(base, hue, amount), base, &text, AA_TEXT_CONTRAST + QUANTIZE_HEADROOM);
    let ((hero_from, hero_to), (back_from, back_to)) = if palette.mode.is_dark() { (DARK_HERO, DARK_BACKDROP) } else { (LIGHT_HERO, LIGHT_BACKDROP) };
    set_tokens!(t {
        gradient_brand_from: c.accent, gradient_brand_to: mix_oklab(c.accent, c.accent_2, ACCENT_SHIFT),
        gradient_success_from: c.success, gradient_success_to: mix_oklab(c.success, c.info, ACCENT_SHIFT),
        gradient_journey_from: c.agent, gradient_journey_to: mix_oklab(c.agent, c.warning, ACCENT_SHIFT),
        gradient_backdrop_from: mix_oklab(c.surface, c.accent, back_from), gradient_backdrop_to: mix_oklab(c.surface, c.accent_2, back_to),
        gradient_hero_from: surface(c.surface, c.accent, hero_from), gradient_hero_to: surface(c.surface, c.accent_2, hero_to),
        gradient_sheen_from: surface(c.elevated, c.accent, SHEEN_TINT), gradient_sheen_to: c.surface,
    });
}
