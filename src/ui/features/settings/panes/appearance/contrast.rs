//! Live WCAG contrast checks of the colors the app actually draws from the edited palette, and
//! their badges.

use super::consts::{GRADE_AA, GRADE_AAA, RATIO_SUFFIX};
use crate::theme::color::{contrast_ratio, to_hex, AAA_TEXT_CONTRAST, AA_TEXT_CONTRAST, AA_UI_CONTRAST};
use crate::theme::{ThemePalette, ThemeTokens};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::{div, Div, FontWeight, ParentElement, Rgba, Styled};
use rust_i18n::t;

/// WCAG level a contrast ratio reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContrastGrade {
    Aaa,
    Aa,
    Fail,
}

impl ContrastGrade {
    /// Grades `ratio` against an AA minimum and an AAA minimum.
    pub fn of(ratio: f32, aa: f32, aaa: f32) -> Self {
        if ratio >= aaa {
            ContrastGrade::Aaa
        } else if ratio >= aa {
            ContrastGrade::Aa
        } else {
            ContrastGrade::Fail
        }
    }
}

/// One drawn color on the surface where it reads worst, with the ratio, its grade and whether the
/// app moved it away from the palette color to get there.
#[derive(Debug, Clone, PartialEq)]
pub struct ContrastCheck {
    /// i18n keys of the foreground and background roles.
    pub fg_role: &'static str,
    pub bg_role: &'static str,
    pub ratio: f32,
    pub grade: ContrastGrade,
    pub adjusted: bool,
}

/// Contrast minimums of a check: text (AA 4.5, AAA 7) or a control outline (AA 3, AAA 4.5).
#[derive(Clone, Copy)]
struct Minimums(f32, f32);

const TEXT: Minimums = Minimums(AA_TEXT_CONTRAST, AAA_TEXT_CONTRAST);
const UI: Minimums = Minimums(AA_UI_CONTRAST, AA_TEXT_CONTRAST);

/// `fg` on the background of `backgrounds` it contrasts least with; `raw` is the palette color it
/// was derived from, when there is one.
fn worst_check(fg_role: &'static str, fg: Rgba, raw: Option<Rgba>, backgrounds: &[(&'static str, Rgba)], min: Minimums) -> ContrastCheck {
    let (bg_role, ratio) = backgrounds
        .iter()
        .map(|&(role, bg)| (role, contrast_ratio(fg, bg)))
        .fold(("", f32::INFINITY), |worst, next| if next.1 < worst.1 { next } else { worst });
    let adjusted = raw.is_some_and(|raw| to_hex(raw) != to_hex(fg));
    ContrastCheck { fg_role, bg_role, ratio, grade: ContrastGrade::of(ratio, min.0, min.1), adjusted }
}

/// Every derived text color on its worst surface, the button labels on their fills (all graded as
/// text) and the control outline and focus ring on their worst surface (graded as UI, 3:1).
pub fn contrast_checks(palette: &ThemePalette, tokens: &ThemeTokens) -> Vec<ContrastCheck> {
    let c = &palette.colors;
    let surfaces = [("appearance.role_bg", tokens.bg_app), ("appearance.role_surface", tokens.bg_card), ("appearance.role_elevated", tokens.bg_elevated)];
    let texts = [
        ("appearance.role_fg", tokens.text_primary, Some(c.fg)),
        ("appearance.role_fg_secondary", tokens.text_secondary, None),
        ("appearance.role_fg_muted", tokens.text_muted, Some(c.fg_muted)),
        ("appearance.role_link", tokens.link_text, Some(c.accent)),
        ("appearance.role_tag", tokens.tag_text, Some(c.accent_2)),
        ("appearance.role_success", tokens.accent_success_text, Some(c.success)),
        ("appearance.role_warning", tokens.warning_text, Some(c.warning)),
        ("appearance.role_danger", tokens.accent_danger_text, Some(c.danger)),
    ];
    let mut checks: Vec<ContrastCheck> = texts.iter().map(|&(role, fg, raw)| worst_check(role, fg, raw, &surfaces, TEXT)).collect();
    checks.push(worst_check("appearance.role_on_accent", tokens.on_accent, None, &[("appearance.role_accent", tokens.accent_brand_fill)], TEXT));
    checks.push(worst_check("appearance.role_on_danger", tokens.on_danger, None, &[("appearance.role_danger_fill", tokens.accent_danger_fill)], TEXT));
    let fields = [surfaces.as_slice(), &[("appearance.role_input", tokens.input_bg)]].concat();
    checks.push(worst_check("appearance.role_border_control", tokens.border_control, Some(c.border), &fields, UI));
    checks.push(worst_check("appearance.role_focus_ring", tokens.focus_ring, Some(c.info), &fields, UI));
    checks
}

/// Badge color and label of a grade (chrome drawn with the app's own tokens).
fn grade_style(grade: ContrastGrade, theme: &ThemeTokens) -> (Rgba, Rgba, String) {
    match grade {
        ContrastGrade::Aaa => (theme.accent_success_subtle, theme.accent_success_text, GRADE_AAA.to_string()),
        ContrastGrade::Aa => (theme.accent_brand_subtle, theme.accent_brand_text, GRADE_AA.to_string()),
        ContrastGrade::Fail => (theme.accent_dialectic_subtle, theme.accent_danger_text, t!("appearance.contrast_fail").to_string()),
    }
}

/// One row: "Muted text on elevated (adjusted)", the ratio and the grade badge.
pub fn render_check(check: &ContrastCheck, theme: &ThemeTokens) -> Div {
    let (fill, ink, label) = grade_style(check.grade, theme);
    let pair = t!("appearance.contrast_pair", fg = t!(check.fg_role), bg = t!(check.bg_role)).to_string();
    let pair = if check.adjusted { t!("appearance.contrast_adjusted", pair = pair).to_string() } else { pair };
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme.spacing_sm)
        .text_size(theme.font_size_xs)
        .child(div().flex_1().truncate().text_color(theme.text_secondary).child(pair))
        .child(div().font_family(theme.font_family_mono.clone()).text_color(theme.text_muted).child(format!("{:.2}{RATIO_SUFFIX}", check.ratio)))
        .child(
            div()
                .px(theme.spacing_sm)
                .rounded(theme.radius_full)
                .bg(fill)
                .text_color(ink)
                .font_weight(FontWeight::SEMIBOLD)
                .when(check.grade == ContrastGrade::Fail, |badge| badge.border(theme.border_width_hairline).border_color(ink))
                .child(label),
        )
}
