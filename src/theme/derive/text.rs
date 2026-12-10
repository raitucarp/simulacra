//! Text colors, contrast-repaired against every surface they are drawn on.

use super::controls::SELECTED_MIN_ALPHA;
use super::surfaces::HOVER_ALPHA;
use crate::theme::color::{composite, ensure_contrast, mix, readable_on, with_alpha, AA_TEXT_CONTRAST, AA_UI_CONTRAST, BLACK, WHITE};
use crate::theme::palette::ThemePalette;
use crate::theme::ThemeTokens;
use gpui_kit::Rgba;

/// How far secondary text moves from the muted color toward the primary foreground.
const SECONDARY_TEXT_MIX: f32 = 0.3;
/// The brand tint of a selected card or tab (matches `accent_brand_subtle`).
const SELECTED_TINT: f32 = 0.125;
/// Contrast headroom over AA, so rounding the colors to 8-bit channels cannot drop text below it.
const QUANTIZE_HEADROOM: f32 = 0.05;

/// Every surface text is drawn on: the app background, card and elevated surface, each plain,
/// hovered (the foreground hover overlay) and selected (the faintest brand tint `selected_bg` takes).
fn text_surfaces(palette: &ThemePalette) -> Vec<Rgba> {
    let c = &palette.colors;
    let bases = [c.bg, c.surface, c.elevated];
    let overlays = [with_alpha(c.fg, HOVER_ALPHA), with_alpha(c.accent, SELECTED_MIN_ALPHA)];
    let tinted = overlays.into_iter().flat_map(|over| bases.map(|base| composite(over, base)));
    bases.into_iter().chain(tinted).collect()
}

/// Primary/secondary/muted text, links, tags, the accents as text, the accent and danger button
/// fills with their labels, plus the readable foreground on scrims.
///
/// Text that misses WCAG AA on any surface it can sit on (see [`text_surfaces`]) is nudged toward
/// white (dark themes) or black (light themes) just far enough to pass. Secondary text sits 30%
/// of the way from the repaired muted text to the primary text, so the two never collapse.
pub(super) fn apply_text(t: &mut ThemeTokens, palette: &ThemePalette) {
    let c = &palette.colors;
    let surfaces = text_surfaces(palette);
    let extreme = if palette.mode.is_dark() { WHITE } else { BLACK };
    let readable = |color| ensure_contrast(color, extreme, &surfaces, AA_TEXT_CONTRAST + QUANTIZE_HEADROOM);
    let (primary, muted) = (readable(c.fg), readable(c.fg_muted));
    let brand_surfaces = [surfaces.as_slice(), &[mix(c.surface, c.accent, SELECTED_TINT), mix(c.elevated, c.accent, SELECTED_TINT)]].concat();
    set_tokens!(t {
        text_primary: primary,
        text_secondary: readable(mix(muted, primary, SECONDARY_TEXT_MIX)),
        text_muted: muted,
        link_text: readable(c.accent), tag_text: readable(c.accent_2),
        accent_brand_text: ensure_contrast(c.accent, extreme, &brand_surfaces, AA_TEXT_CONTRAST + QUANTIZE_HEADROOM),
        accent_user_text: readable(c.accent_2), accent_agent_text: readable(c.agent),
        accent_dialectic_text: readable(c.warning), accent_success_text: readable(c.success),
        accent_danger_text: readable(c.danger), warning_text: readable(c.warning),
        on_overlay: WHITE,
    });
    apply_button_fills(t, palette);
}

/// The accent and danger button fills and their labels.
fn apply_button_fills(t: &mut ThemeTokens, palette: &ThemePalette) {
    let (accent_fill, accent_label) = button_fill(palette.colors.accent);
    let (danger_fill, danger_label) = button_fill(palette.colors.danger);
    set_tokens!(t { accent_brand_fill: accent_fill, accent_danger_fill: danger_fill, on_accent: accent_label, on_danger: danger_label });
}

/// A filled button colour and its label, the label read at 4.5:1 like any text.
///
/// The label keeps the palette's own look (white wherever white reaches 3:1, else black) and the
/// fill moves away from it (darker under white, lighter under black) only as far as 4.5:1 needs,
/// so most palettes keep their accent exactly.
fn button_fill(accent: Rgba) -> (Rgba, Rgba) {
    let label = readable_on(accent, WHITE, BLACK, AA_UI_CONTRAST);
    let away = if label == WHITE { BLACK } else { WHITE };
    (ensure_contrast(accent, away, &[label], AA_TEXT_CONTRAST), label)
}
