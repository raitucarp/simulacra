//! Text colors, contrast-repaired against every surface they are drawn on.

use crate::theme::color::{ensure_contrast, mix, readable_on, AA_TEXT_CONTRAST, AA_UI_CONTRAST, BLACK, WHITE};
use crate::theme::palette::ThemePalette;
use crate::theme::ThemeTokens;
use gpui_kit::Rgba;

/// How far secondary text moves from the muted color toward the primary foreground.
const SECONDARY_TEXT_MIX: f32 = 0.3;
/// The brand tint of a selected card or tab (matches `accent_brand_subtle`).
const SELECTED_TINT: f32 = 0.125;

/// Primary/secondary/muted text, the link colour (L1), the accent and danger button fills with
/// their labels, plus the readable foreground on scrims.
///
/// Text that misses WCAG AA on the app background, card or elevated surface is nudged toward
/// white (dark themes) or black (light themes) just far enough to pass.
pub(super) fn apply_text(t: &mut ThemeTokens, palette: &ThemePalette) {
    let c = &palette.colors;
    let surfaces = [c.bg, c.surface, c.elevated];
    let extreme = if palette.mode.is_dark() { WHITE } else { BLACK };
    let readable = |color| ensure_contrast(color, extreme, &surfaces, AA_TEXT_CONTRAST);
    let (accent_fill, accent_label) = button_fill(c.accent);
    let (danger_fill, danger_label) = button_fill(c.danger);
    set_tokens!(t {
        text_primary: readable(c.fg),
        text_secondary: readable(mix(c.fg_muted, c.fg, SECONDARY_TEXT_MIX)),
        text_muted: readable(c.fg_muted),
        link_text: readable(c.accent),
        accent_brand_text: ensure_contrast(c.accent, extreme, &[c.bg, c.surface, c.elevated, mix(c.surface, c.accent, SELECTED_TINT), mix(c.elevated, c.accent, SELECTED_TINT)], AA_TEXT_CONTRAST),
        accent_brand_fill: accent_fill,
        accent_danger_fill: danger_fill,
        on_accent: accent_label,
        on_danger: danger_label,
        on_overlay: WHITE,
    });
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
