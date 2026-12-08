//! Post properties in the shell's data host: the open picker and manage sheets, the keys whose
//! backlinks the inspector shows expanded, and the picker's text fields.

use super::view::AppView;
use crate::ui::features::properties::{ManageDialog, PickerDialog};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use rust_i18n::t;

/// The open property sheets.
#[derive(Default)]
pub struct PropertySheets {
    pub picker: Option<PickerDialog>,
    pub manage: Option<ManageDialog>,
    /// The keys whose backlinks the inspector lists post by post.
    pub open_backlinks: Vec<String>,
}

impl PropertySheets {
    /// Whether one of them is open.
    pub fn any_open(&self) -> bool {
        self.picker.is_some() || self.manage.is_some()
    }
}

/// The picker's fields: the key, the search of the post it points at, and the note.
pub struct PropertyInputs {
    pub key: Entity<InputState>,
    pub find: Entity<InputState>,
    pub note: Entity<InputState>,
}

fn field(placeholder: &str, window: &mut Window, cx: &mut Context<AppView>) -> Entity<InputState> {
    let placeholder = t!(placeholder).to_string();
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

impl PropertyInputs {
    pub(super) fn new(window: &mut Window, cx: &mut Context<AppView>) -> Self {
        Self { key: field("properties.picker.key_placeholder", window, cx), find: field("properties.picker.find_placeholder", window, cx), note: field("properties.picker.note_placeholder", window, cx) }
    }

    /// Every field.
    pub fn all(&self) -> [&Entity<InputState>; 3] {
        [&self.key, &self.find, &self.note]
    }

    /// The suggestions follow the key as it is typed (Enter picks it); the posts follow the search.
    pub(super) fn subscribe(&self, window: &mut Window, cx: &mut Context<AppView>) -> Vec<Subscription> {
        let key = cx.subscribe_in(&self.key, window, |this: &mut AppView, _, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                this.refresh_property_suggestions(cx);
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.on_property_event(crate::ui::features::properties::PropertyEvent::PickKey(String::new()), window, cx),
            _ => {}
        });
        let find = cx.subscribe_in(&self.find, window, |this: &mut AppView, _, event: &InputEvent, _, cx| {
            if matches!(event, InputEvent::Change) {
                this.refresh_property_candidates(cx);
                cx.notify();
            }
        });
        vec![key, find]
    }
}
