//! One version in the stream: its picture (the bump's badge, the retraction mark or the first
//! revision), what it belongs to (a rule, a publication, a frame board), the opening words,
//! `v1.1.0 → v1.2.0`, who and when, the changelog note, and the word diff folded under "Show
//! changes".

use super::diff::render_ops;
use super::{send, VersionsEvent, VersionsView};
use crate::domain::data::history::stream::VersionEvent;
use crate::domain::data::history::VersionMark;
use crate::domain::post::KindKey;
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::composer::{bump_label_key, version_label};
use crate::ui::features::data::{format_time, render_stats, tr};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, VersionArt};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

/// The stream's key of `event` (its diff folds by it).
pub fn entry_key(event: &VersionEvent) -> String {
    format!("{}@{}", event.post, event.to)
}

/// The picture of `event`: the retraction mark, the first revision, else its bump's badge.
pub(super) fn entry_art(event: &VersionEvent) -> VersionArt {
    match (event.mark, event.first) {
        (Some(VersionMark::Retracted), _) => VersionArt::Retracted,
        (_, true) => VersionArt::FirstRevision,
        _ => VersionArt::bump(event.bump),
    }
}

/// `v1.1.0 → v1.2.0` (just the new number when the old one is unknown).
pub(super) fn step_text(event: &VersionEvent) -> String {
    match event.from {
        Some(from) => t!("versions.step", from = version_label(from), to = version_label(event.to)).to_string(),
        None => version_label(event.to),
    }
}

/// "Minor · Ada · 12 Nov 09:30", with the mark when the version is more than an edit.
fn meta_line(event: &VersionEvent, author: &str, theme: &ThemeTokens) -> Div {
    let mark = event.mark.map(|mark| t!(&format!("versions.mark.{}", mark.key()), name = author).to_string());
    let parts = [Some(tr(bump_label_key(event.bump))), Some(author.to_string()), mark, Some(format_time(event.at))];
    let text = parts.into_iter().flatten().collect::<Vec<_>>().join(" \u{b7} ");
    div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(text)
}

/// The icon and words of what a version belongs to, when it is not a post: a rule, a
/// publication or a frame board.
pub(super) fn kind_badge(kind: KindKey) -> Option<(LucideIcon, &'static str)> {
    match kind {
        KindKey::Rule => Some((LucideIcon::Zap, "versions.kind.rule")),
        KindKey::Publication => Some((LucideIcon::Library, "versions.kind.publication")),
        KindKey::Frame => Some((LucideIcon::LayoutGrid, "versions.kind.frame")),
        _ => None,
    }
}

fn kind_chip(event: &VersionEvent, theme: &ThemeTokens) -> Option<Div> {
    let (icon, key) = kind_badge(event.kind)?;
    Some(div().flex_none().flex().items_center().gap(theme.spacing_3xs).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(icon.icon().xsmall()).child(tr(key)))
}

fn note_line(event: &VersionEvent, theme: &ThemeTokens) -> Div {
    let (text, colour) = if event.note.is_empty() { (tr("versions.no_note"), theme.text_muted) } else { (event.note.clone(), theme.text_primary) };
    div().text_size(theme.font_size_sm).text_color(colour).child(text)
}

fn actions(event: &VersionEvent, open: bool, view: &VersionsView<'_>, theme: &ThemeTokens) -> Div {
    let key = entry_key(event);
    let toggle_label = if open { tr("versions.hide_changes") } else { tr("versions.show_changes") };
    let toggle = send(&view.on_event, VersionsEvent::ToggleDiff(key.clone()));
    let timeline = send(&view.on_event, VersionsEvent::OpenTimeline(event.post.clone()));
    let diff = Button::new(dev_ids::item(dev_ids::VERSION_DIFF, &key)).ghost().xsmall().icon(LucideIcon::GitCompareArrows.icon()).label(toggle_label).on_click(move |_, w, cx| toggle(w, cx));
    let tree = Button::new(SharedString::from(format!("version-timeline-{key}"))).ghost().xsmall().icon(LucideIcon::GitBranch.icon()).label(tr("versions.open_timeline")).on_click(move |_, w, cx| timeline(w, cx));
    div().flex().flex_wrap().gap(theme.spacing_2xs).child(diff).child(tree)
}

/// The entry's card.
pub(super) fn render_entry(event: &VersionEvent, author: &str, view: &VersionsView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let open = view.expanded.contains(&entry_key(event));
    let art = Illustration::asset(entry_art(event).path(), VersionArt::KIND).width(theme.art_spot_width);
    let step = div().font_family(theme.font_family_mono.clone()).text_size(theme.font_size_xs).text_color(theme.accent_brand_text).child(step_text(event));
    let title = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).when(event.mark == Some(VersionMark::Retracted), |t| t.line_through()).child(event.title.clone());
    let title = div().flex().flex_wrap().items_center().gap(theme.spacing_2xs).children(kind_chip(event, theme)).child(title);
    let text = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(title).child(step).child(meta_line(event, author, theme)).child(note_line(event, theme));
    let diff = open.then(|| div().flex().flex_col().gap(theme.spacing_2xs).child(render_stats(&event.diff(), theme)).child(render_ops(&event.diff(), view.diff_mode, theme)));
    let card = div()
        .id(dev_ids::item(dev_ids::VERSION_ENTRY, &entry_key(event)))
        .flex_1()
        .min_w(theme.docs_card_min_width)
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .p(theme.card_padding)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(if event.current { theme.accent_brand_border } else { theme.border_subtle })
        .child(div().flex().items_start().gap(theme.control_gap).child(art).child(text))
        .child(actions(event, open, view, theme))
        .children(diff);
    observed(card)
}
