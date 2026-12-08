//! The preview card of one generated agent: avatar, name and essence with the five trait bars
//! on the left; their voice, a sample post and their first beliefs on the right. What the
//! last tweak changed is tinted.

use super::labels::{section, tr};
use crate::state::forge::conjure::AgentSpec;
use crate::state::forge::field_label_key;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::illustration::render_avatar_mode;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

const NAME_KEY: &str = "name";
const ESSENCE_KEY: &str = "essence";
const VOICE_KEY: &str = "voice_sample";
const POST_KEY: &str = "sample_post";
const BELIEFS_KEY: &str = "beliefs";
const PERCENT: f32 = 100.0;

/// Tints `block` when `key` is among the changed keys.
fn mark(block: Div, key: &str, changed: &[String], theme: &ThemeTokens) -> Div {
    let hit = changed.iter().any(|c| c == key);
    block.rounded(theme.radius_sm).when(hit, |b| b.bg(theme.accent_brand_subtle).px(theme.spacing_2xs))
}

/// One labelled bar of a `0..=100` score.
fn bar(label: String, value: u8, hit: bool, theme: &ThemeTokens) -> Div {
    let fill = if hit { theme.accent_brand } else { theme.accent_dialectic };
    let track = div()
        .flex_1()
        .h(theme.conjure_bar_height)
        .rounded(theme.radius_full)
        .bg(theme.bg_card)
        .child(div().h_full().rounded(theme.radius_full).bg(fill).w(relative(f32::from(value) / PERCENT)));
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .text_size(theme.font_size_2xs)
        .text_color(if hit { theme.text_primary } else { theme.text_secondary })
        .child(div().w(theme.conjure_bar_label_width).truncate().child(label))
        .child(track)
        .child(div().w(theme.conjure_bar_value_width).text_right().child(value.to_string()))
}

/// The five bars.
fn bars(spec: &AgentSpec, changed: &[String], theme: &ThemeTokens) -> Div {
    let rows = spec.trait_bars().map(|(field, value)| {
        let key = field_label_key(field.path());
        bar(t!(key.as_str()).to_string(), value, changed.iter().any(|c| c == field.path()), theme)
    });
    div().flex().flex_col().gap(theme.spacing_2xs).children(rows)
}

/// Avatar, name, handle and occupation.
pub(super) fn identity(spec: &AgentSpec, avatar: Pixels, changed: &[String], theme: &ThemeTokens) -> Div {
    let profile = spec.profile();
    let picture = profile.config.avatar.as_ref().and_then(|mode| render_avatar_mode(mode, avatar, theme));
    let name = div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).truncate().child(profile.name.clone());
    let meta = format!("{} · {}", profile.handle, profile.config.occupation);
    let names = div().flex_1().min_w_0().flex().flex_col().child(mark(name, NAME_KEY, changed, theme)).child(div().truncate().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(meta));
    div().flex().items_center().gap(theme.inline_gap).children(picture).child(names)
}

fn quote(text: &str, theme: &ThemeTokens) -> Div {
    div().pl(theme.spacing_sm).border_l(theme.border_width_threadline).border_color(theme.accent_brand_border).text_size(theme.font_size_xs).italic().text_color(theme.text_secondary).child(text.to_string())
}

fn post(spec: &AgentSpec, theme: &ThemeTokens) -> Div {
    let text = div().text_size(theme.font_size_xs).text_color(theme.text_primary).child(spec.sample_post.clone());
    div().p(theme.spacing_sm).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle).child(text)
}

fn beliefs(spec: &AgentSpec, theme: &ThemeTokens) -> Option<Div> {
    (!spec.beliefs.is_empty()).then(|| {
        let rows = spec.beliefs.iter().map(|b| div().text_size(theme.font_size_2xs).text_color(theme.text_secondary).child(format!("• {} ({}%)", b.proposition, b.credence)));
        div().flex().flex_col().gap(theme.spacing_3xs).children(rows)
    })
}

/// The whole card.
pub(super) fn render_preview(spec: &AgentSpec, changed: &[String], theme: &ThemeTokens) -> impl IntoElement {
    let left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .child(identity(spec, theme.conjure_avatar_size, changed, theme))
        .child(mark(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(spec.essence.clone()), ESSENCE_KEY, changed, theme))
        .child(bars(spec, changed, theme));
    let mut right = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .child(section(tr("voice"), theme))
        .child(mark(quote(&spec.voice_sample, theme), VOICE_KEY, changed, theme))
        .child(section(tr("sample_post"), theme))
        .child(mark(post(spec, theme), POST_KEY, changed, theme));
    if let Some(list) = beliefs(spec, theme) {
        right = right.child(section(tr("beliefs"), theme)).child(mark(list, BELIEFS_KEY, changed, theme));
    }
    div()
        .flex()
        .gap(theme.section_gap)
        .p(theme.card_padding)
        .rounded(theme.radius_lg)
        .bg(theme.bg_app)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .child(left)
        .child(right)
        .dev_id(dev_ids::CONJURE_PREVIEW)
}
