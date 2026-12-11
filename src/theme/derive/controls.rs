//! Control outlines, the focus ring and selection colors, each held to its WCAG minimum.
//!
//! Fields, checkboxes and toggles are outlined in `border_control` and focus shows in
//! `focus_ring`, both at 3:1 (WCAG 1.4.11) on every surface a control sits on. A selected row,
//! chip or tab is tinted with `selected_bg`, as strong as the text on it allows, and marked in
//! `border_selected` at 3:1, so selection never rests on a faint tint alone.

use crate::theme::color::{composite, ensure_contrast, min_contrast, with_alpha, AA_TEXT_CONTRAST, AA_UI_CONTRAST, BLACK, WHITE};
use crate::theme::palette::ThemePalette;
use crate::theme::ThemeTokens;
use gpui_kit::Rgba;

/// Brand alpha of the selected tint: the preferred strength and the faintest it may fade to.
/// Text is repaired against the faintest (see `text::text_surfaces`), so it always fits.
pub(super) const SELECTED_MAX_ALPHA: f32 = 0.125;
pub(super) const SELECTED_MIN_ALPHA: f32 = 0.06;
/// How much the selected tint fades per step while text on it misses AA.
const SELECTED_ALPHA_STEP: f32 = 0.005;
/// Contrast headroom over each minimum, so rounding to 8-bit channels cannot drop below it.
const QUANTIZE_HEADROOM: f32 = 0.05;

/// The selected tint, the selected marker, the control outline, the focus ring and the text
/// selection. Runs after the text colors, which the selected tint and text selection keep readable.
pub(super) fn apply_controls(t: &mut ThemeTokens, palette: &ThemePalette) {
    let c = &palette.colors;
    let bases = [c.bg, c.surface, c.elevated];
    let extreme = if palette.mode.is_dark() { WHITE } else { BLACK };
    let texts = [t.text_primary, t.text_secondary, t.text_muted, t.link_text, t.tag_text, t.accent_brand_text, t.accent_user_text, t.accent_agent_text, t.accent_dialectic_text, t.accent_success_text, t.accent_danger_text, t.warning_text];
    let selected_bg = selected_tint(c.accent, &bases, &texts);
    let selected = bases.map(|base| composite(selected_bg, base));
    let marked = [bases.as_slice(), &selected].concat();
    let fields = [c.bg, c.surface, c.elevated, t.input_bg];
    let ui = AA_UI_CONTRAST + QUANTIZE_HEADROOM;
    set_tokens!(t {
        selected_bg: selected_bg, accent_brand_subtle: selected_bg, // brand badges and chips are text-safe the same way
        border_selected: ensure_contrast(c.accent, extreme, &marked, ui),
        border_control: ensure_contrast(c.border, t.text_primary, &fields, ui),
        focus_ring: ensure_contrast(c.info, extreme, &fields, ui),
        selection: ensure_contrast(c.selection, c.bg, &[t.text_primary, t.text_secondary], AA_TEXT_CONTRAST + QUANTIZE_HEADROOM),
    });
}

/// The accent at the strongest alpha (from [`SELECTED_MAX_ALPHA`] down to [`SELECTED_MIN_ALPHA`])
/// at which every text color (neutral and accent) still reads at AA over it on every base surface.
fn selected_tint(accent: Rgba, bases: &[Rgba], texts: &[Rgba]) -> Rgba {
    let steps = ((SELECTED_MAX_ALPHA - SELECTED_MIN_ALPHA) / SELECTED_ALPHA_STEP).round() as u32;
    let reads = |alpha: f32| {
        let tinted: Vec<Rgba> = bases.iter().map(|base| composite(with_alpha(accent, alpha), *base)).collect();
        texts.iter().all(|text| min_contrast(*text, &tinted) >= AA_TEXT_CONTRAST + QUANTIZE_HEADROOM)
    };
    let alpha = (0..=steps).map(|step| SELECTED_MAX_ALPHA - step as f32 * SELECTED_ALPHA_STEP).find(|alpha| reads(*alpha)).unwrap_or(SELECTED_MIN_ALPHA);
    with_alpha(accent, alpha)
}

