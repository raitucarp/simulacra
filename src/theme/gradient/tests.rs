use super::Gradient;
use crate::theme::color::{contrast_ratio, mix_oklab, AA_TEXT_CONTRAST, BLACK, WHITE};
use crate::theme::derive::derive_default_tokens;
use crate::theme::registry::ThemeRegistry;
use crate::theme::ThemeTokens;
use gpui_kit::Rgba;

/// Points sampled along a gradient.
const SAMPLES: usize = 8;
/// Largest drift per channel of a color that goes through Oklab and back.
const DRIFT: f32 = 0.01;

#[test]
fn text_stays_readable_along_every_gradient_that_carries_it() {
    for palette in ThemeRegistry::global().all() {
        let theme = derive_default_tokens(palette);
        for gradient in Gradient::ALL.into_iter().filter(|g| g.carries_text()) {
            let (from, to) = gradient.stops(&theme);
            for step in 0..=SAMPLES {
                let at = mix_oklab(from, to, step as f32 / SAMPLES as f32);
                for (role, text) in [("primary", theme.text_primary), ("secondary", theme.text_secondary), ("muted", theme.text_muted)] {
                    let ratio = contrast_ratio(text, at);
                    assert!(ratio >= AA_TEXT_CONTRAST, "{}: {role} text on {gradient:?} at {step}/{SAMPLES} = {ratio:.2}", palette.id);
                }
            }
        }
    }
}

#[test]
fn accent_gradients_start_at_the_palette_accent_and_move() {
    for palette in ThemeRegistry::global().all() {
        let theme = derive_default_tokens(palette);
        assert_eq!(Gradient::Brand.stops(&theme).0, theme.accent_brand, "{}", palette.id);
        assert_eq!(Gradient::Success.stops(&theme).0, theme.accent_success, "{}", palette.id);
        for gradient in [Gradient::Success, Gradient::Journey] {
            let (from, to) = gradient.stops(&theme);
            assert_ne!(from, to, "{}: {gradient:?} has one color", palette.id);
        }
    }
}

#[test]
fn every_gradient_token_fills_something() {
    let theme = ThemeTokens::default();
    for gradient in Gradient::ALL {
        assert!(!theme.gradient(gradient).is_transparent(), "{gradient:?}");
    }
    let mut flat = theme.clone();
    flat.gradient_hero_to = flat.gradient_hero_from;
    assert!(flat.gradient(Gradient::Hero).as_solid().is_some(), "equal stops fall back to a plain color");
    assert!(theme.gradient(Gradient::Brand).as_solid().is_none());
}

#[test]
fn oklab_mixing_reaches_both_ends_and_stays_in_gamut() {
    let close = |a: Rgba, b: Rgba| [a.r - b.r, a.g - b.g, a.b - b.b].into_iter().all(|d| d.abs() < DRIFT);
    let theme = ThemeTokens::default();
    for other in [WHITE, BLACK, theme.accent_success] {
        assert!(close(mix_oklab(theme.accent_brand, other, 0.0), theme.accent_brand) && close(mix_oklab(theme.accent_brand, other, 1.0), other));
        let middle = mix_oklab(theme.accent_brand, other, 0.5);
        assert!([middle.r, middle.g, middle.b, middle.a].into_iter().all(|v| (0.0..=1.0).contains(&v)), "{middle:?}");
    }
}
