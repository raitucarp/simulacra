use super::contrast::{contrast_checks, ContrastGrade};
use super::filter::{is_visible, matches_query, ModeFilter};
use crate::theme::color::{contrast_ratio, AA_TEXT_CONTRAST, AA_UI_CONTRAST};
use crate::theme::derive::derive_default_tokens;
use crate::theme::{PaletteMode, ThemeRegistry};
use gpui_kit::rgb;

#[test]
fn search_matches_name_id_and_credit_case_insensitively() {
    let registry = ThemeRegistry::global();
    let dracula = registry.get("dracula").expect("dracula");
    assert!(matches_query(dracula, ""));
    assert!(matches_query(dracula, "DRAC"));
    assert!(matches_query(dracula, "zeno rocha"));
    assert!(!matches_query(dracula, "solarized"));
}

#[test]
fn mode_filter_partitions_the_gallery() {
    let all = ThemeRegistry::global().all();
    let count = |filter| all.iter().filter(|p| is_visible(p, "", filter)).count();
    assert_eq!(count(ModeFilter::All), all.len());
    assert_eq!(count(ModeFilter::Dark) + count(ModeFilter::Light), all.len());
    assert!(all.iter().filter(|p| is_visible(p, "", ModeFilter::Light)).all(|p| p.mode == PaletteMode::Light));
    assert_eq!(count(ModeFilter::Light), ThemeRegistry::global().by_mode(PaletteMode::Light).count());
}

#[test]
fn contrast_grades_follow_wcag_thresholds() {
    assert_eq!(ContrastGrade::of(7.1, 4.5, 7.0), ContrastGrade::Aaa);
    assert_eq!(ContrastGrade::of(4.5, 4.5, 7.0), ContrastGrade::Aa);
    assert_eq!(ContrastGrade::of(4.49, 4.5, 7.0), ContrastGrade::Fail);
}

#[test]
fn every_bundled_palette_passes_every_badge() {
    for palette in ThemeRegistry::global().all() {
        let checks = contrast_checks(palette, &derive_default_tokens(palette));
        assert_eq!(checks.len(), 12, "eight text colors, two button labels, the field outline and the focus ring");
        for check in checks {
            assert_ne!(check.grade, ContrastGrade::Fail, "{}: {} on {}", palette.id, check.fg_role, check.bg_role);
        }
    }
}

#[test]
fn a_bad_custom_color_is_graded_as_drawn_and_marked_adjusted() {
    let mut palette = ThemeRegistry::global().default_palette().clone();
    palette.colors.fg_muted = rgb(0x202020);
    let tokens = derive_default_tokens(&palette);
    let checks = contrast_checks(&palette, &tokens);
    let muted = checks.iter().find(|c| c.fg_role == "appearance.role_fg_muted").expect("a muted text check");
    assert!(muted.adjusted, "the app lifts the muted color, and the checker says so");
    assert_ne!(muted.grade, ContrastGrade::Fail, "graded as the app draws it, not as picked");
    let worst = [tokens.bg_app, tokens.bg_card, tokens.bg_elevated].map(|bg| contrast_ratio(tokens.text_muted, bg)).into_iter().fold(f32::INFINITY, f32::min);
    assert_eq!(muted.ratio, worst, "the derived token on its worst surface");
}

#[test]
fn controls_are_graded_at_ui_contrast() {
    let palette = ThemeRegistry::global().default_palette();
    let checks = contrast_checks(palette, &derive_default_tokens(palette));
    let border = checks.iter().find(|c| c.fg_role == "appearance.role_border_control").expect("a field outline check");
    assert!(border.ratio >= AA_UI_CONTRAST && border.ratio < AA_TEXT_CONTRAST, "held to 3:1, just past it: {}", border.ratio);
    assert_eq!(border.grade, ContrastGrade::Aa, "a 3:1 outline passes, though it would fail as text");
}
