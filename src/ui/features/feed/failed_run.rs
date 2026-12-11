//! A failed agent run (U-13), shown where its post would have appeared: under the post it
//! answered, or above the stream for a new post. Nothing was posted in the agent's name; the
//! row says who could not write and why, with Retry, "Open AI settings" when the fix is there,
//! and Dismiss.

use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// What one failed-run row shows.
#[derive(Debug, Clone, PartialEq)]
pub struct FailedRunRow {
    pub id: u64,
    /// The post it answered (`None`: a new post).
    pub parent: Option<PostId>,
    /// "Ada couldn't reply".
    pub title: String,
    /// The plain reason ("Couldn't reach the AI service").
    pub reason: String,
    /// The fix is in Settings › AI & Models (a missing or refused key).
    pub settings: bool,
}

/// What a row asks the shell to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailedRunEvent {
    Retry(u64),
    Dismiss(u64),
    OpenSettings,
}

pub type FailedRunAction = Rc<dyn Fn(FailedRunEvent, &mut Window, &mut App)>;

/// The session's failed runs for the stream, and where their buttons go.
#[derive(Clone, Default)]
pub struct FailedRows {
    pub rows: Rc<[FailedRunRow]>,
    pub on_event: Option<FailedRunAction>,
}

impl FailedRows {
    /// The rows of runs that answered `post`.
    pub fn under<'a>(&'a self, post: &'a PostId) -> impl Iterator<Item = &'a FailedRunRow> + 'a {
        self.rows.iter().filter(move |row| row.parent.as_ref() == Some(post))
    }

    /// The rows of new posts that were not written.
    pub fn roots(&self) -> impl Iterator<Item = &FailedRunRow> + '_ {
        self.rows.iter().filter(|row| row.parent.is_none())
    }

    /// Each row of `rows`, rendered.
    pub fn render<'a>(&self, rows: impl Iterator<Item = &'a FailedRunRow>, theme: &ThemeTokens) -> Vec<AnyElement> {
        let Some(on_event) = &self.on_event else { return Vec::new() };
        rows.map(|row| render_failed_run(row, on_event, theme)).collect()
    }
}

fn button(id: String, label: String, event: FailedRunEvent, on_event: &FailedRunAction) -> Button {
    let on_event = on_event.clone();
    Button::new(SharedString::from(id)).ghost().xsmall().label(label).on_click(move |_, window, cx| on_event(event, window, cx))
}

/// One row: the danger mark, who could not write, why, and its buttons.
pub fn render_failed_run(row: &FailedRunRow, on_event: &FailedRunAction, theme: &ThemeTokens) -> AnyElement {
    let id = row.id.to_string();
    let mut actions = vec![button(format!("{}-{id}", dev_ids::FAILED_RUN_RETRY), t!("ai_failure.retry").to_string(), FailedRunEvent::Retry(row.id), on_event)];
    if row.settings {
        actions.push(button(format!("{}-{id}", dev_ids::FAILED_RUN_SETTINGS), t!("ai_failure.open_settings").to_string(), FailedRunEvent::OpenSettings, on_event));
    }
    actions.push(button(format!("{}-{id}", dev_ids::FAILED_RUN_DISMISS), t!("trigger.status.dismiss").to_string(), FailedRunEvent::Dismiss(row.id), on_event));
    let words = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_danger_text).child(row.title.clone()))
        .child(div().text_color(theme.text_secondary).child(t!("ai_failure.row_reason", reason = row.reason.as_str()).to_string()));
    div()
        .dev_id(dev_ids::item(dev_ids::FAILED_RUN, &id))
        .mx(theme.panel_padding)
        .my(theme.spacing_2xs)
        .flex()
        .items_center()
        .gap(theme.control_gap)
        .px(theme.spacing_sm)
        .py(theme.spacing_xs)
        .rounded(theme.radius_md)
        .bg(theme.bg_callout)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_danger)
        .text_size(theme.font_size_xs)
        .child(Icon::new(LucideIcon::CircleAlert).small().text_color(theme.accent_danger_text))
        .child(words)
        .child(div().flex().flex_none().gap(theme.spacing_3xs).children(actions))
        .into_any_element()
}
