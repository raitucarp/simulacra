//! The card's lock and semver badge (immutable posts): `🔒 v1.2.0` on an immutable post, the
//! version alone on an agent's revised post. Hovering it shows the mini changelog; a click
//! opens the post's history. Other edited posts keep the quiet "edited" mark.

use super::events::DataEvent;
use super::post_menu::DataControls;
use super::text::tr;
use crate::ui::components::DevId;
use crate::domain::data::history::SemVer;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::composer::version_label;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

/// The badge's version and whether it shows the lock; `None` when the card shows none.
pub(super) fn badge_of(controls: &DataControls) -> Option<(SemVer, bool)> {
    let locked = controls.immutable || controls.immutable_by_setting;
    let current = controls.versions.as_ref().map(|versions| versions.current);
    match (locked, current) {
        (true, current) => Some((current.unwrap_or(SemVer::ORIGINAL), true)),
        (false, Some(current)) if controls.by_agent && controls.revisions > 0 => Some((current, false)),
        _ => None,
    }
}

/// The hover text: the newest changelog lines, or that nothing changed yet.
fn changelog_text(controls: &DataControls) -> String {
    let lines = controls.versions.as_ref().map(|versions| versions.changelog.clone()).unwrap_or_default();
    let title = tr("versions.badge.title");
    if lines.is_empty() {
        return format!("{title}\n{}", tr("versions.badge.unchanged"));
    }
    std::iter::once(title).chain(lines).collect::<Vec<_>>().join("\n")
}

/// The badge, or `None` when the card shows none.
pub fn render_version_badge(controls: &DataControls, theme: &ThemeTokens) -> Option<AnyElement> {
    let (version, locked) = badge_of(controls)?;
    let (on_event, post) = (controls.on_event.clone(), controls.post_id.clone());
    let tooltip = changelog_text(controls);
    let hover = theme.text_secondary;
    let badge = div()
        .dev_id(dev_ids::item(dev_ids::POST_VERSION_BADGE, post.as_str()))
        .flex_none()
        .flex()
        .items_center()
        .gap(theme.spacing_3xs)
        .px(theme.spacing_2xs)
        .rounded(theme.radius_full)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .font_family(theme.font_family_mono.clone())
        .text_size(theme.font_size_2xs)
        .text_color(theme.text_muted)
        .hover(move |style| style.text_color(hover))
        .when(locked, |badge| badge.child(Icon::new(LucideIcon::Lock).xsmall()))
        .when(controls.edited_tooltip(), |badge| badge.tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tooltip.clone()).build(window, cx)))
        .on_click(move |_, window, cx| on_event(DataEvent::OpenPostHistory(post.clone()), window, cx))
        .child(version_label(version));
    Some(badge.into_any_element())
}
