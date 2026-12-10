//! The two-step picker of a new property: first its key (typed, or one of the suggestions: the
//! keys already used, then the starter set, each with its small icon), then the post it points
//! at (found by its words, each with a preview), optionally pinned to the post's current
//! version and with a note.

use super::keys::{key_icon, key_label, version_badge};
use super::PropertyEvent;
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::data::sheet::{footer, heading, hint, notice, sheet_frame, tick_row, SheetParts};
use crate::ui::features::data::{tr, DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const SHEET_ID: &str = "property-picker-sheet";

/// Where the picker is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickerStep {
    Key,
    Target,
}

/// A post the property may point at, with what its preview shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    pub id: PostId,
    pub title: String,
    pub author: String,
    pub icon: LucideIcon,
    /// The version it shows (`None` until its first edit).
    pub version: Option<SemVer>,
}

/// The picker's state.
#[derive(Clone)]
pub struct PickerDialog {
    pub post_id: PostId,
    pub step: PickerStep,
    /// The key picked (empty on the key step).
    pub key: String,
    pub key_input: Entity<InputState>,
    pub find_input: Entity<InputState>,
    pub note_input: Entity<InputState>,
    pub suggestions: Vec<String>,
    pub candidates: Vec<Candidate>,
    pub chosen: Option<PostId>,
    pub pin: bool,
    /// The post is someone else's: the property is kept as the user's annotation.
    pub annotation: bool,
    pub problem: Option<String>,
}

pub(super) fn send(on_event: &DataAction, event: PropertyEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(DataEvent::Property(event.clone()), window, cx)
}

fn row_frame(id: String, selected: bool, theme: &ThemeTokens) -> Stateful<Div> {
    let (hover, bg) = (theme.hover_bg, if selected { theme.accent_brand_subtle } else { theme.bg_card });
    div().id(SharedString::from(id)).flex().items_center().gap(theme.inline_gap).px(theme.spacing_sm).py(theme.spacing_xs).rounded(theme.radius_md).bg(bg).border(theme.border_width_hairline).border_color(if selected { theme.accent_brand } else { theme.border_subtle }).cursor_pointer().hover(move |row| row.bg(hover))
}

fn suggestion(key: &str, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let icon = Icon::new(key_icon(key)).size(theme.icon_size_xs).text_color(theme.accent_brand_text);
    let label = div().text_size(theme.font_size_xs).text_color(theme.text_primary).child(key_label(key));
    row_frame(format!("property-key-{}", key.replace(' ', "_")), false, theme).rounded(theme.radius_full).child(icon).child(label).on_click(send(on_event, PropertyEvent::PickKey(key.to_string())))
}

fn key_step(dialog: &PickerDialog, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let chips = dialog.suggestions.iter().map(|key| suggestion(key, on_event, theme));
    let field = div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("properties.picker.key_label"), theme)).child(Input::new(&dialog.key_input));
    let suggested = div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("properties.picker.suggestions"), theme)).child(div().flex().flex_wrap().gap(theme.spacing_xs).children(chips));
    div().flex().flex_col().gap(theme.stack_gap).child(hint(tr("properties.picker.key_hint"), theme)).child(field).child(suggested)
}

fn candidate(item: &Candidate, chosen: bool, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let icon = Icon::new(if chosen { LucideIcon::CircleCheck } else { item.icon }).size(theme.icon_size_sm).text_color(if chosen { theme.accent_success_text } else { theme.text_muted });
    let title = div().text_size(theme.font_size_xs).text_color(theme.text_primary).line_clamp(2).text_ellipsis().child(item.title.clone());
    let version = item.version.map(version_badge).unwrap_or_default();
    let meta = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(format!("{} {version}", item.author));
    row_frame(format!("property-target-{}", item.id), chosen, theme).items_start().child(icon).child(div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(title).child(meta)).on_click(send(on_event, PropertyEvent::PickTarget(item.id.clone())))
}

fn target_step(dialog: &PickerDialog, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let key = div().flex().items_center().gap(theme.inline_gap).child(Icon::new(key_icon(&dialog.key)).size(theme.icon_size_sm).text_color(theme.accent_brand_text)).child(div().flex_1().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(key_label(&dialog.key))).child(Button::new("property-picker-back").ghost().xsmall().icon(Icon::new(LucideIcon::ArrowLeft)).label(tr("properties.picker.change_key")).on_click(send(on_event, PropertyEvent::BackToKey)));
    let rows = dialog.candidates.iter().map(|item| candidate(item, dialog.chosen.as_ref() == Some(&item.id), on_event, theme));
    let empty = dialog.candidates.is_empty().then(|| hint(tr("properties.picker.no_posts"), theme));
    let find = div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("properties.picker.post_label"), theme)).child(Input::new(&dialog.find_input)).children(rows).children(empty);
    let toggle = on_event.clone();
    let pin = tick_row("property-picker-pin", tr("properties.picker.pin"), dialog.pin, Rc::new(move |window, cx| toggle(DataEvent::Property(PropertyEvent::TogglePin), window, cx)), theme);
    let note = div().flex().flex_col().gap(theme.spacing_xs).child(heading(tr("properties.picker.note_label"), theme)).child(Input::new(&dialog.note_input));
    div().flex().flex_col().gap(theme.stack_gap).child(key).child(find).child(pin).child(note)
}

/// The overlay.
pub fn render_picker_sheet(dialog: &PickerDialog, on_event: DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let problem = dialog.problem.clone().map(|text| notice(LucideIcon::CircleAlert, text, theme.accent_danger, theme));
    let annotation = dialog.annotation.then(|| notice(LucideIcon::Info, tr("properties.annotation_hint"), theme.accent_dialectic, theme));
    let step = match dialog.step {
        PickerStep::Key => key_step(dialog, &on_event, theme),
        PickerStep::Target => target_step(dialog, &on_event, theme),
    };
    let body = div().flex().flex_col().gap(theme.stack_gap).children(annotation).child(div().dev_id(dev_ids::PROPERTY_PICKER).child(step)).children(problem);
    let (next, icon, label) = match dialog.step {
        PickerStep::Key => (PropertyEvent::PickKey(String::new()), LucideIcon::ArrowRight, tr("properties.picker.next")),
        PickerStep::Target => (PropertyEvent::Save, LucideIcon::Check, tr("properties.picker.save")),
    };
    let buttons = footer(theme).child(Button::new("property-picker-cancel").ghost().small().label(tr("data.cancel")).on_click(send(&on_event, PropertyEvent::Close))).child(Button::new("property-picker-next").primary().small().icon(Icon::new(icon)).label(label).on_click(send(&on_event, next)));
    let closing = on_event.clone();
    let step_name = t!(if dialog.step == PickerStep::Key { "properties.picker.step_key" } else { "properties.picker.step_post" }).to_string();
    let parts = SheetParts { dirty: false, id: SHEET_ID, icon: LucideIcon::Waypoints, title: tr("properties.picker.title"), subtitle: Some(step_name), body, footer: buttons, on_close: Rc::new(move |window, cx| closing(DataEvent::Property(PropertyEvent::Close), window, cx)) };
    sheet_frame(parts, theme)
}
