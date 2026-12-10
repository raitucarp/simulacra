//! One property as a chip: its key with the key's icon, an arrow, then the live title of the
//! target with the target's kind icon and its author's avatar, and a small version badge when
//! the property is pinned. Resting the pointer shows a preview card; a click opens the target.

use super::keys::{key_icon, key_label, kind_icon, target_title, version_badge};
use crate::domain::post::properties::PostProperty;
use crate::domain::{Post, PostId, Profile};
use crate::theme::ThemeTokens;
use crate::ui::atoms::render_profile_avatar;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::hover_card::HoverCard;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Lines of the target's text the preview shows.
const PREVIEW_LINES: usize = 4;

/// Opens a post.
pub type OpenTarget = Rc<dyn Fn(PostId, &mut Window, &mut App) + 'static>;

/// What one chip shows, resolved by the caller.
pub struct ChipParts<'a> {
    /// Tells apart the places one property appears at once (element ids).
    pub scope: String,
    pub property: &'a PostProperty,
    /// Kept as the user's annotation on someone else's post.
    pub annotation: bool,
    pub target: Option<&'a Post>,
    pub author: Option<&'a Profile>,
    /// Shows the key before the arrow (a table's column already names it).
    pub show_key: bool,
}

fn small_icon(icon: LucideIcon, colour: Rgba, theme: &ThemeTokens) -> Icon {
    Icon::new(icon).size(theme.icon_size_xs).text_color(colour)
}

fn badge(text: String, theme: &ThemeTokens) -> Div {
    div().flex_none().px(theme.spacing_2xs).rounded(theme.radius_sm).bg(theme.accent_brand_subtle).font_family(theme.font_family_mono.clone()).text_size(theme.font_size_2xs).text_color(theme.accent_brand_text).child(text)
}

/// The chip without its hover card.
fn trigger(parts: &ChipParts<'_>, theme: &ThemeTokens) -> Div {
    let key = parts.show_key.then(|| {
        let label = div().flex_none().font_weight(FontWeight::MEDIUM).text_color(theme.text_secondary).child(key_label(&parts.property.key));
        div().flex().flex_none().items_center().gap(theme.spacing_3xs).child(small_icon(key_icon(&parts.property.key), theme.accent_brand, theme)).child(label).child(small_icon(LucideIcon::ArrowRight, theme.text_muted, theme))
    });
    let kind = parts.target.map(|target| small_icon(kind_icon(target), theme.text_muted, theme));
    let title = div().min_w_0().max_w(theme.saved_chip_max_width).truncate().text_color(theme.text_primary).child(target_title(parts.target));
    let avatar = parts.author.map(|author| render_profile_avatar(author, theme.icon_size_sm, theme));
    let pinned = parts.property.pinned_version.map(|version| badge(version_badge(version), theme));
    let edge = if parts.annotation { theme.accent_dialectic } else { theme.border_subtle };
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_2xs)
        .px(theme.spacing_xs)
        .py(theme.spacing_3xs)
        .rounded(theme.radius_full)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(edge)
        .text_size(theme.font_size_2xs)
        .children(key)
        .children(kind)
        .child(title)
        .children(avatar)
        .children(pinned)
}

/// What the preview card shows, owned so the card can be built whenever it opens.
struct Preview {
    key: String,
    author: Option<Profile>,
    body: String,
    note: Option<String>,
    pinned: Option<String>,
    annotation: bool,
}

impl Preview {
    fn of(parts: &ChipParts<'_>) -> Self {
        let property = parts.property;
        Self {
            key: property.key.clone(),
            author: parts.author.cloned(),
            body: parts.target.filter(|target| !target.is_locked()).map_or_else(|| target_title(parts.target), |target| target.content.clone()),
            note: property.note.clone(),
            pinned: property.pinned_version.map(version_badge),
            annotation: parts.annotation,
        }
    }

    /// The card: the key, who wrote the target, its text, the note, the pin, whose property it is.
    fn card(&self, theme: &ThemeTokens) -> Div {
        let muted = |text: String| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(text);
        let author = self.author.as_ref().map(|author| div().flex().items_center().gap(theme.spacing_xs).child(render_profile_avatar(author, theme.icon_size_md, theme)).child(div().font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(author.name.clone())));
        let text = div().text_size(theme.font_size_xs).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).line_clamp(PREVIEW_LINES).text_ellipsis().child(self.body.clone());
        let key = div().flex().items_center().gap(theme.spacing_3xs).child(small_icon(key_icon(&self.key), theme.accent_brand, theme)).child(muted(key_label(&self.key)));
        let note = self.note.clone().map(|note| muted(format!("“{note}”")));
        let pinned = self.pinned.clone().map(|version| muted(t!("properties.pinned_to", version = version).to_string()));
        let annotation = self.annotation.then(|| muted(t!("properties.annotation_hint").to_string()));
        div().w(theme.profile_card_width).max_w_full().p(theme.card_padding).flex().flex_col().gap(theme.spacing_xs).child(key).children(author).child(text).children(note).children(pinned).children(annotation)
    }
}

/// The chip with its preview on hover; a click opens the target (when there is one).
pub fn property_chip(parts: ChipParts<'_>, on_open: Option<OpenTarget>, theme: &ThemeTokens) -> AnyElement {
    let id = SharedString::from(format!("property-chip-{}", parts.scope));
    let target = parts.target.filter(|target| !target.is_locked()).map(|target| target.id.clone());
    let hover = theme.hover_bg;
    let mut chip = trigger(&parts, theme).id(id.clone());
    if let (Some(open), Some(target)) = (on_open, target) {
        // Only a chip that opens something takes the pointer and the hover fill.
        chip = chip.cursor_pointer().hover(move |style| style.bg(hover)).on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation()).on_click(move |_, window, cx| {
            cx.stop_propagation();
            open(target.clone(), window, cx);
        });
    }
    let (card, theme) = (Preview::of(&parts), theme.clone());
    HoverCard::new(id).anchor(Anchor::TopLeft).trigger(chip).content(move |_, _, _| card.card(&theme)).into_any_element()
}
