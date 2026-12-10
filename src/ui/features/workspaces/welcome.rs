//! The welcome of a workspace, shown in the center column the first time it opens and while
//! it lists no place: its picture, what it is for, and a tile for each of its places.

use super::model::Workspace;
use super::places::place_by_key;
use super::{display_name, WorkspaceAction, WorkspaceHandler};
use crate::theme::ThemeTokens;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, WorkspaceArt};
use crate::ui::motion::MotionExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

/// A tile opening the place `key`.
fn place_tile(key: &'static str, index: usize, on: &WorkspaceHandler, theme: &ThemeTokens) -> Option<AnyElement> {
    let place = place_by_key(key)?;
    let (on, hover_bg) = (on.clone(), theme.hover_bg);
    let tile = div()
        .dev_id(dev_ids::item(dev_ids::WORKSPACE_PLACE, key))
        .w(theme.workspace_tile_width)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .p(theme.card_padding)
        .rounded(theme.radius_lg)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_card)
        .cursor_pointer()
        .hover(move |style| style.bg(hover_bg))
        .pressable(theme, t!(place.label_key).to_string(), std::rc::Rc::new(move |window, cx| on(WorkspaceAction::OpenPlace(key), window, cx)))
        .child(div().text_color(theme.accent_brand_text).child(Icon::new(place.icon).size(theme.icon_size_sm)))
        .child(div().text_size(theme.font_size_sm).text_color(theme.text_primary).child(t!(place.label_key).to_string()));
    Some(tile.stagger_in(SharedString::from(format!("workspace-place-{key}")), index, theme).into_any_element())
}

/// The title and the paragraph: a custom workspace says so under its own name.
fn words(ws: &Workspace) -> (String, String) {
    if ws.is_builtin() {
        (tr(&ws.kind.welcome_key("title")), tr(&ws.kind.welcome_key("body")))
    } else {
        (display_name(ws), t!("workspaces.welcome.custom.body").to_string())
    }
}

/// The tiles of its places, or a word that they are on the way.
fn places(ws: &Workspace, on: &WorkspaceHandler, theme: &ThemeTokens) -> Div {
    let tiles: Vec<AnyElement> = ws.place_keys().into_iter().enumerate().filter_map(|(index, key)| place_by_key(key).and_then(|place| place_tile(place.key, index, on, theme))).collect();
    if tiles.is_empty() {
        let key = if ws.is_builtin() { "workspaces.welcome.coming" } else { "workspaces.welcome.empty" };
        let note = div().max_w(theme.workspace_welcome_max_width).text_size(theme.font_size_sm).text_color(theme.text_muted).text_center().child(t!(key).to_string());
        return div().flex().justify_center().child(note);
    }
    div().flex().flex_wrap().justify_center().gap(theme.control_gap).children(tiles)
}

/// The welcome of `ws`; "Start" sends [`WorkspaceAction::Welcomed`].
pub fn render_welcome(ws: &Workspace, on: &WorkspaceHandler, theme: &ThemeTokens) -> impl IntoElement {
    let (title, body) = words(ws);
    let art = Illustration::asset(ws.kind.art().path(), WorkspaceArt::KIND).width(theme.workspace_welcome_art_width);
    let start = on.clone();
    let has_places = !ws.place_keys().is_empty();
    let column = div()
        .max_w(theme.workspace_welcome_max_width)
        .flex()
        .flex_col()
        .items_center()
        .gap(theme.section_gap)
        .child(art)
        .child(div().text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(title))
        .child(div().text_size(theme.font_size_base).text_color(theme.text_secondary).text_center().child(body))
        .child(places(ws, on, theme))
        .children(has_places.then(|| {
            Button::new(dev_ids::WORKSPACE_START)
                .primary()
                .icon(Icon::new(LucideIcon::ArrowRight))
                .label(t!("workspaces.welcome.start").to_string())
                .on_click(move |_, window, cx| start(WorkspaceAction::Welcomed, window, cx))
        }));
    div().dev_id(dev_ids::WORKSPACE_WELCOME).size_full().flex().justify_center().overflow_hidden().p(theme.panel_padding).child(column)
}
