use super::*;
use crate::theme::color::{composite, contrast_ratio, min_contrast, relative_luminance, AA_TEXT_CONTRAST, AA_UI_CONTRAST, WHITE};
use crate::theme::palette::PaletteMode;
use crate::theme::registry::{ThemeRegistry, DEFAULT_PALETTE_ID};
use gpui_kit::{px, rgb, rgba, Rgba};

/// Largest per-channel drift (0–1) tolerated against the Simulacra Midnight look (OLED-black page,
/// lifted cards and raised surfaces since U-34).
const LEGACY_TOLERANCE: f32 = 16.0 / 255.0;

fn palette(id: &str) -> &'static crate::theme::ThemePalette {
    ThemeRegistry::global().get(id).unwrap_or_else(|| panic!("missing palette {id}"))
}

fn assert_close(name: &str, actual: Rgba, expected: Rgba) {
    let drift = [actual.r - expected.r, actual.g - expected.g, actual.b - expected.b, actual.a - expected.a]
        .map(f32::abs)
        .into_iter()
        .fold(0.0, f32::max);
    assert!(drift <= LEGACY_TOLERANCE, "{name}: {actual:?} drifted from {expected:?} by {drift}");
}

#[test]
fn simulacra_midnight_keeps_its_look() {
    let t = derive_default_tokens(palette(DEFAULT_PALETTE_ID));
    let legacy = [
        ("bg_app", t.bg_app, rgb(0x000000)), ("bg_card", t.bg_card, rgb(0x111114)),
        ("bg_elevated", t.bg_elevated, rgb(0x19191d)), ("bg_feed_post", t.bg_feed_post, rgb(0x000000)),
        ("border", t.border, rgb(0x2a2a30)), ("border_subtle", t.border_subtle, rgb(0x222226)),
        ("border_strong", t.border_strong, rgb(0x36363c)), ("border_selected", t.border_selected, rgb(0x8b5cf6)),
        ("text_primary", t.text_primary, rgb(0xf4f4f5)), ("text_secondary", t.text_secondary, rgb(0xafafb4)),
        ("text_muted", t.text_muted, rgb(0x919198)), ("accent_brand", t.accent_brand, rgb(0x8b5cf6)),
        ("accent_user", t.accent_user, rgb(0x38bdf8)), ("accent_dialectic", t.accent_dialectic, rgb(0xeab308)),
        ("accent_success", t.accent_success, rgb(0x10b981)), ("accent_danger", t.accent_danger, rgb(0xef4444)),
        ("hover_bg", t.hover_bg, rgba(0xf4f4f512)), ("bg_tab_active", t.bg_tab_active, rgba(0xf4f4f512)),
        ("bg_callout", t.bg_callout, rgba(0x8b5cf612)), ("brand_subtle", t.accent_brand_subtle, rgba(0x8b5cf620)),
        ("bg_scrim", t.bg_scrim, rgba(0x000000dd)),
    ];
    for (name, actual, expected) in legacy {
        assert_close(name, actual, expected);
    }
    assert_eq!(t.mode, PaletteMode::Dark);
    assert_eq!(t.font_size_base, px(14.0));
    assert_eq!(t.spacing_lg, px(16.0));
    assert_eq!(t.radius_md, px(8.0));
}

#[test]
fn derivation_is_deterministic() {
    for palette in ThemeRegistry::global().all() {
        let a = derive_tokens(palette, Density::Cozy, TypeScale::Large, RadiusScale::Round);
        let b = derive_tokens(palette, Density::Cozy, TypeScale::Large, RadiusScale::Round);
        assert_eq!(a, b, "{}", palette.id);
        assert_eq!(serde_json::to_string(&a).ok(), serde_json::to_string(&b).ok());
    }
}

#[test]
fn every_preset_passes_the_contrast_guard() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        for (role, text) in [("text_primary", t.text_primary), ("text_muted", t.text_muted)] {
            for (surface, bg) in [("bg_app", t.bg_app), ("bg_card", t.bg_card), ("bg_elevated", t.bg_elevated)] {
                let ratio = contrast_ratio(text, bg);
                assert!(ratio >= AA_TEXT_CONTRAST, "{}: {role} on {surface} = {ratio:.2}", palette.id);
            }
        }
        for (role, label, fill) in [("on_accent", t.on_accent, t.accent_brand_fill), ("on_danger", t.on_danger, t.accent_danger_fill)] {
            let ratio = contrast_ratio(label, fill);
            assert!(ratio >= AA_TEXT_CONTRAST, "{}: {role} = {ratio:.2}", palette.id);
        }
    }
}

#[test]
fn button_fills_keep_the_accent_when_its_label_already_reads() {
    let light = derive_default_tokens(palette("github-light"));
    assert_eq!((light.accent_brand_fill, light.accent_danger_fill), (light.accent_brand, light.accent_danger));
    let dark = derive_default_tokens(palette(DEFAULT_PALETTE_ID));
    assert_eq!((dark.on_accent, dark.on_danger), (WHITE, WHITE), "the default keeps white labels");
    assert!(relative_luminance(dark.accent_brand_fill) < relative_luminance(dark.accent_brand), "violet darkens a little for white");
    assert_close("accent_brand_fill", dark.accent_brand_fill, dark.accent_brand);
}

#[test]
fn light_palettes_get_light_mode_overlays() {
    let t = derive_default_tokens(palette("one-light"));
    assert_eq!(t.mode, PaletteMode::Light);
    assert_eq!(t.bg_feed_post, t.bg_app, "feed posts sit on the app background");
    let hovered = composite(t.hover_bg, t.bg_card);
    assert!(relative_luminance(hovered) < relative_luminance(t.bg_card), "hover must darken");
    let dark = derive_default_tokens(palette(DEFAULT_PALETTE_ID));
    assert!(t.shadow.a < dark.shadow.a && t.bg_scrim.a < dark.bg_scrim.a);
    assert!(relative_luminance(t.text_primary) < relative_luminance(t.bg_app));
}

#[test]
fn code_fill_tints_the_feed_in_both_modes_and_keeps_text_readable() {
    let light = derive_default_tokens(palette("one-light"));
    let dark = derive_default_tokens(palette(DEFAULT_PALETTE_ID));
    let on = |t: &crate::theme::ThemeTokens| composite(t.bg_code, t.bg_feed_post);
    assert!(relative_luminance(on(&light)) < relative_luminance(light.bg_feed_post), "light code fill darkens");
    assert!(relative_luminance(on(&dark)) > relative_luminance(dark.bg_feed_post), "dark code fill lightens");
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        let ratio = contrast_ratio(t.text_primary, on(&t));
        assert!(ratio >= AA_TEXT_CONTRAST, "{}: code text on bg_code = {ratio:.2}", palette.id);
    }
}

#[test]
fn syntax_colors_read_on_the_code_fill_and_differ_from_plain_text() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        for surface in [t.bg_feed_post, t.bg_card, t.bg_elevated] {
            let fill = composite(t.bg_code, surface);
            for (name, color) in [("keyword", t.code_keyword), ("type", t.code_type), ("string", t.code_string), ("number", t.code_number), ("comment", t.code_comment)] {
                let ratio = contrast_ratio(color, fill);
                assert!(ratio >= AA_TEXT_CONTRAST, "{}: code {name} on bg_code = {ratio:.2}", palette.id);
            }
        }
        assert_ne!(t.code_keyword, t.text_primary, "{}: keywords stand out", palette.id);
    }
}

#[test]
fn spoiler_fill_is_opaque_and_stands_apart_from_the_feed() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        assert_eq!(t.spoiler_fill.a, 1.0, "{}: text in the fill color must vanish into it", palette.id);
        assert!(contrast_ratio(t.spoiler_fill, t.bg_feed_post) >= SPOILER_MIN_CONTRAST, "{}: hidden spoiler is visible as a block", palette.id);
        assert!(t.spoiler_revealed_bg.a < 1.0, "{}: revealed spoilers only tint", palette.id);
    }
}

/// A hidden spoiler only has to read as a block, not as text.
const SPOILER_MIN_CONTRAST: f32 = 1.3;

#[test]
fn scales_resize_metrics_but_not_colors() {
    let p = palette(DEFAULT_PALETTE_ID);
    let compact = derive_tokens(p, Density::Compact, TypeScale::Small, RadiusScale::Sharp);
    let cozy = derive_tokens(p, Density::Cozy, TypeScale::Large, RadiusScale::Round);
    assert!(compact.spacing_lg < cozy.spacing_lg);
    assert!(compact.font_size_base < cozy.font_size_base);
    assert!(compact.radius_md < cozy.radius_md);
    assert_eq!(compact.radius_full, cozy.radius_full);
    assert_eq!(compact.bg_card, cozy.bg_card);
    assert_eq!(compact.titlebar_height, cozy.titlebar_height);
}

#[test]
fn semantic_spacing_follows_density_and_pairs_padding_with_gaps() {
    let p = palette(DEFAULT_PALETTE_ID);
    let t = derive_default_tokens(p);
    let roles = [
        (t.panel_padding, 16.0), (t.section_gap, 16.0), (t.panel_padding_compact, 8.0), (t.stack_gap, 12.0),
        (t.card_padding, 12.0), (t.control_gap, 8.0), (t.inline_gap, 4.0), (t.paragraph_break_height, 8.0),
    ];
    for (value, expected) in roles {
        assert_eq!(value, px(expected));
    }
    assert_eq!(t.panel_padding, t.section_gap);
    assert_eq!(t.card_padding, t.stack_gap);
    for density in [Density::Compact, Density::Cozy] {
        let scaled = derive_tokens(p, density, TypeScale::default(), RadiusScale::default());
        assert_eq!(scaled.panel_padding, scaled.spacing_lg);
        assert_eq!(scaled.card_padding, scaled.spacing_md);
        assert_ne!(scaled.panel_padding, t.panel_padding);
        assert_eq!(scaled.dot_size_sm, t.dot_size_sm, "indicator sizes do not follow density");
    }
}

/// Every surface text can sit on: the app background, card and elevated surface, each plain,
/// hovered and selected.
fn text_surfaces(t: &crate::theme::ThemeTokens) -> Vec<Rgba> {
    let bases = [t.bg_app, t.bg_card, t.bg_elevated];
    let tinted = [t.hover_bg, t.selected_bg].into_iter().flat_map(|over| bases.map(|base| composite(over, base)));
    bases.into_iter().chain(tinted).collect()
}

/// Every text token with its name.
fn text_tokens(t: &crate::theme::ThemeTokens) -> [(&'static str, Rgba); 12] {
    [
        ("text_primary", t.text_primary), ("text_secondary", t.text_secondary), ("text_muted", t.text_muted),
        ("link_text", t.link_text), ("tag_text", t.tag_text), ("accent_brand_text", t.accent_brand_text),
        ("accent_user_text", t.accent_user_text), ("accent_agent_text", t.accent_agent_text),
        ("accent_dialectic_text", t.accent_dialectic_text), ("accent_success_text", t.accent_success_text),
        ("accent_danger_text", t.accent_danger_text), ("warning_text", t.warning_text),
    ]
}

#[test]
fn every_text_token_reads_on_plain_hovered_and_selected_surfaces() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        let surfaces = text_surfaces(&t);
        for (name, color) in text_tokens(&t) {
            let ratio = min_contrast(color, &surfaces);
            assert!(ratio >= AA_TEXT_CONTRAST, "{}: {name} = {ratio:.2} on its worst surface", palette.id);
        }
    }
}

#[test]
fn accent_text_keeps_the_palette_color_wherever_it_already_reads() {
    for palette in ThemeRegistry::global().all() {
        let (c, t) = (&palette.colors, derive_default_tokens(palette));
        let surfaces = text_surfaces(&t);
        for (name, raw, text) in [("success", c.success, t.accent_success_text), ("danger", c.danger, t.accent_danger_text), ("agent", c.agent, t.accent_agent_text), ("tag", c.accent_2, t.tag_text)] {
            if min_contrast(raw, &surfaces) >= AA_TEXT_CONTRAST + QUANTIZE_HEADROOM {
                assert_eq!(text, raw, "{}: {name} reads already and must not move", palette.id);
            }
        }
    }
}

/// The headroom the derivation keeps over AA (so 8-bit rounding cannot drop below it).
const QUANTIZE_HEADROOM: f32 = 0.05;

#[test]
fn controls_focus_and_selection_markers_reach_ui_contrast() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        let fields = [t.bg_app, t.bg_card, t.bg_elevated, t.input_bg];
        let selected = [t.bg_app, t.bg_card, t.bg_elevated].map(|base| composite(t.selected_bg, base));
        let marked = [t.bg_app, t.bg_card, t.bg_elevated, selected[0], selected[1], selected[2]];
        for (name, color, on) in [("border_control", t.border_control, &fields[..]), ("focus_ring", t.focus_ring, &fields[..]), ("border_selected", t.border_selected, &marked[..])] {
            let ratio = min_contrast(color, on);
            assert!(ratio >= AA_UI_CONTRAST, "{}: {name} = {ratio:.2}", palette.id);
        }
        for (name, text) in [("text_primary", t.text_primary), ("text_secondary", t.text_secondary)] {
            let ratio = contrast_ratio(text, t.selection);
            assert!(ratio >= AA_TEXT_CONTRAST, "{}: {name} on the text selection = {ratio:.2}", palette.id);
        }
        assert!(t.selected_bg.a > 0.0 && t.accent_brand_subtle == t.selected_bg, "{}: one text-safe brand tint", palette.id);
    }
}

#[test]
fn secondary_text_stands_above_muted_text() {
    for palette in ThemeRegistry::global().all() {
        let t = derive_default_tokens(palette);
        let on_bg = |text| contrast_ratio(text, t.bg_app);
        assert!(on_bg(t.text_muted) < on_bg(t.text_secondary), "{}: secondary text stands above muted text", palette.id);
    }
}

/// The least contrast of the card and the elevated surface over the page, and of a hovered row
/// over its surface, in the default theme (U-34; they were 1.05, 1.11 and 1.06).
const CARD_MIN_STEP: f32 = 1.1;
const ELEVATED_MIN_STEP: f32 = 1.18;
const HOVER_MIN_STEP: f32 = 1.1;

#[test]
fn the_default_theme_separates_its_layers_and_shows_hover() {
    let t = derive_default_tokens(palette(DEFAULT_PALETTE_ID));
    assert!(contrast_ratio(t.bg_card, t.bg_app) >= CARD_MIN_STEP, "card on the page");
    assert!(contrast_ratio(t.bg_elevated, t.bg_app) >= ELEVATED_MIN_STEP, "popover on the page");
    assert!(relative_luminance(t.bg_elevated) > relative_luminance(t.bg_card), "popovers sit above cards");
    for base in [t.bg_app, t.bg_card, t.bg_elevated] {
        assert!(contrast_ratio(composite(t.hover_bg, base), base) >= HOVER_MIN_STEP, "hover on {base:?}");
        assert!(contrast_ratio(composite(t.pressed_bg, base), base) > contrast_ratio(composite(t.hover_bg, base), base));
    }
    assert_eq!(t.bg_app, rgb(0x000000), "the page stays OLED black");
}
