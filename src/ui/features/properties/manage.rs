//! Every property of one post: each row with its key, its target and buttons to move it up or
//! down or remove it; "Add property…"; the guide card of how properties work. A post without
//! properties shows the empty properties picture instead.

use crate::ui::components::NamedButton;
use super::keys::{key_icon, key_label, version_badge};
use super::picker::send;
use super::PropertyEvent;
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::components::{art_state, ArtState, DevId};
use crate::ui::dev_ids;
use crate::ui::features::data::sheet::{footer, heading, hint, notice, sheet_frame, SheetParts};
use crate::ui::features::data::{tr, DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, GuideKey, Illustration};
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use std::rc::Rc;

const SHEET_ID: &str = "property-manage-sheet";
/// The guide's points: their icons and locale keys.
const GUIDE_POINTS: [(LucideIcon, &str); 3] = [(LucideIcon::Waypoints, "properties.guide.point_link"), (LucideIcon::Tag, "properties.guide.point_keys"), (LucideIcon::Search, "properties.guide.point_find")];

/// One property as the sheet lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageRow {
    pub key: String,
    pub target: PostId,
    pub title: String,
    pub icon: LucideIcon,
    pub pinned: Option<SemVer>,
}

/// The sheet's state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManageDialog {
    pub post_id: PostId,
    pub rows: Vec<ManageRow>,
    /// The post is someone else's: the rows are the user's annotations on it.
    pub annotation: bool,
    pub problem: Option<String>,
}

fn row(dialog: &ManageDialog, at: usize, item: &ManageRow, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let post = &dialog.post_id;
    let button = |name: &str, icon: LucideIcon, event: PropertyEvent, enabled: bool| Button::new(SharedString::from(format!("property-{name}-{at}"))).ghost().small().icon(Icon::new(icon)).named(rust_i18n::t!(match name { "up" => "a11y.move_up", "down" => "a11y.move_down", _ => "a11y.remove" }).to_string()).disabled(!enabled).on_click(send(on_event, event));
    let up = button("up", LucideIcon::ArrowUp, PropertyEvent::Move(post.clone(), at, at.saturating_sub(1)), at > 0);
    let down = button("down", LucideIcon::ArrowDown, PropertyEvent::Move(post.clone(), at, at + 1), at + 1 < dialog.rows.len());
    let remove = button("remove", LucideIcon::X, PropertyEvent::Remove(post.clone(), at), true);
    let key = div().flex().flex_none().items_center().gap(theme.spacing_3xs).child(Icon::new(key_icon(&item.key)).size(theme.icon_size_xs).text_color(theme.accent_brand_text)).child(div().text_size(theme.font_size_xs).font_weight(FontWeight::MEDIUM).text_color(theme.text_secondary).child(key_label(&item.key)));
    let target = div().id(SharedString::from(format!("property-row-target-{at}"))).flex_1().min_w_0().flex().items_center().gap(theme.spacing_3xs).cursor_pointer().on_click(send(on_event, PropertyEvent::Open(item.target.clone()))).child(Icon::new(item.icon).size(theme.icon_size_xs).text_color(theme.text_muted)).child(div().min_w_0().truncate().text_size(theme.font_size_xs).text_color(theme.text_primary).child(item.title.clone()));
    let pinned = item.pinned.map(|version| div().flex_none().text_size(theme.font_size_2xs).font_family(theme.font_family_mono.clone()).text_color(theme.accent_brand_text).child(version_badge(version)));
    div().flex().items_center().gap(theme.inline_gap).px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle).child(key).child(target).children(pinned).child(up).child(down).child(remove)
}

/// "How properties work": the picture and three points, each beside its icon.
pub fn guide_card(theme: &ThemeTokens) -> Div {
    let art = div().flex_none().p(theme.spacing_sm).rounded(theme.radius_md).bg(theme.gradient(Gradient::Backdrop)).child(Illustration::scene(GuideKey::Properties).width(theme.art_spot_width));
    let points = GUIDE_POINTS.iter().map(|(icon, key)| div().flex().items_start().gap(theme.inline_gap).child(Icon::new(*icon).size(theme.icon_size_sm).text_color(theme.accent_brand_text)).child(div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(tr(key))));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("properties.guide.title"), theme)).children(points);
    div().flex().flex_wrap().items_center().gap(theme.stack_gap).p(theme.spacing_sm).rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border_subtle).child(art).child(words)
}

/// The overlay.
pub fn render_manage_sheet(dialog: &ManageDialog, on_event: DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let rows = dialog.rows.iter().enumerate().map(|(at, item)| row(dialog, at, item, &on_event, theme));
    let empty = dialog.rows.is_empty().then(|| art_state(ArtState::titled(Illustration::empty(EmptyKey::NoProperties).width(theme.art_empty_width), tr("properties.empty.title"), tr("properties.empty.hint")), theme));
    let annotation = dialog.annotation.then(|| notice(LucideIcon::Info, tr("properties.annotation_hint"), theme.accent_dialectic, theme));
    let problem = dialog.problem.clone().map(|text| notice(LucideIcon::CircleAlert, text, theme.accent_danger, theme));
    let list = div().dev_id(dev_ids::PROPERTY_MANAGE).flex().flex_col().gap(theme.spacing_xs).children(rows).children(empty);
    let body = div().flex().flex_col().gap(theme.stack_gap).children(annotation).child(hint(tr("properties.manage.hint"), theme)).child(list).children(problem).child(guide_card(theme));
    let add = Button::new("property-manage-add").primary().small().icon(Icon::new(LucideIcon::Plus)).label(tr("properties.menu.add")).on_click(send(&on_event, PropertyEvent::Add(dialog.post_id.clone(), None)));
    let buttons = footer(theme).child(Button::new("property-manage-done").ghost().small().label(tr("properties.manage.done")).on_click(send(&on_event, PropertyEvent::Close))).child(add);
    let closing = on_event.clone();
    let parts = SheetParts { dirty: false, id: SHEET_ID, icon: LucideIcon::Waypoints, title: tr("properties.manage.title"), subtitle: Some(crate::i18n::t_count("properties.manage.count", dialog.rows.len())), body, footer: buttons, on_close: Rc::new(move |window, cx| closing(DataEvent::Property(PropertyEvent::Close), window, cx)) };
    sheet_frame(parts, theme)
}
