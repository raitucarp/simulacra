//! Post properties in the shell: the one router of their events, the open sheet with the event
//! closing it, the manage sheet's rows and what every card's menu needs to list recent keys.

use super::super::view::AppView;
use crate::domain::post::properties::{PropertyEdit, PropertyProblem};
use crate::domain::PostId;
use crate::ui::features::data::{tr, DataAction, DataEvent};
use crate::ui::features::properties::keys::{kind_icon, target_title};
use crate::ui::features::properties::manage::ManageRow;
use crate::ui::features::properties::{render_manage_sheet, render_picker_sheet, ManageDialog, PropertyEvent, PropertySource, RECENT_KEYS};
use crate::ui::icons::LucideIcon;
use gpui_kit::*;
use rust_i18n::t;

/// What a problem says.
pub(super) fn problem_text(problem: &PropertyProblem) -> String {
    match problem {
        PropertyProblem::Failed(reason) => t!("properties.problem.failed", reason = reason).to_string(),
        other => tr(&format!("properties.problem.{}", other.key())),
    }
}

impl AppView {
    /// Routes one property event.
    pub(in crate::ui::features::shell) fn on_property_event(&mut self, event: PropertyEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            PropertyEvent::Add(id, key) => self.open_property_picker(id, key, window, cx),
            PropertyEvent::PickKey(key) => self.pick_property_key(key, window, cx),
            PropertyEvent::BackToKey => self.property_back_to_key(window, cx),
            PropertyEvent::PickTarget(target) => self.pick_property_target(target),
            PropertyEvent::TogglePin => self.data.ideas.properties.picker.iter_mut().for_each(|dialog| dialog.pin = !dialog.pin),
            PropertyEvent::Save => self.save_property(window, cx),
            PropertyEvent::Close => self.close_property_sheet(window, cx),
            PropertyEvent::Manage(id) => self.data.ideas.properties.manage = self.manage_dialog(&id),
            PropertyEvent::Remove(id, at) => self.change_properties(id, PropertyEdit::Remove(at), window, cx),
            PropertyEvent::Move(id, from, to) => self.change_properties(id, PropertyEdit::Move { from, to }, window, cx),
            PropertyEvent::ToggleBacklinks(key) => {
                let open = &mut self.data.ideas.properties.open_backlinks;
                if open.contains(&key) { open.retain(|item| item != &key) } else { open.push(key) }
            }
            PropertyEvent::Open(id) => {
                let sheets = &mut self.data.ideas.properties;
                (sheets.picker, sheets.manage) = (None, None);
                self.select_post(id, window, cx);
            }
        }
        cx.notify();
    }

    /// The open property sheet (the picker over the manage sheet) and the event closing it.
    pub(in crate::ui::features::shell) fn property_overlay(&self, on_event: DataAction) -> Option<(Stateful<Div>, DataEvent)> {
        let (sheets, theme) = (&self.data.ideas.properties, &self.theme);
        let closing = DataEvent::Property(PropertyEvent::Close);
        if let Some(dialog) = &sheets.picker {
            return Some((render_picker_sheet(dialog, on_event, theme), closing));
        }
        sheets.manage.as_ref().map(|dialog| (render_manage_sheet(dialog, on_event, theme), closing))
    }

    /// What every card's menu and the inspector need this render.
    pub(in crate::ui::features::shell) fn property_source(&self) -> PropertySource {
        PropertySource { recent_keys: self.state.recent_property_keys(RECENT_KEYS), open_backlinks: self.data.ideas.properties.open_backlinks.clone() }
    }

    /// The manage sheet of post `id`: its own properties, or the user's annotations on someone else's post.
    pub(super) fn manage_dialog(&self, id: &PostId) -> Option<ManageDialog> {
        let post = self.state.get_post(id).filter(|post| !post.is_locked())?;
        let annotation = !self.state.author_of(post).is_human_persona();
        let list = if annotation { &post.extras.annotations } else { &post.extras.properties };
        let rows = list
            .iter()
            .map(|property| {
                let target = self.state.get_post(&property.value).filter(|target| !target.is_locked());
                ManageRow { key: property.key.clone(), target: property.value.clone(), title: target_title(self.state.get_post(&property.value)), icon: target.map_or(LucideIcon::MessageSquare, kind_icon), pinned: property.pinned_version }
            })
            .collect();
        Some(ManageDialog { post_id: id.clone(), rows, annotation, problem: None })
    }

    /// Removes or moves one property from the manage sheet; the sheet shows the result or what went wrong.
    fn change_properties(&mut self, id: PostId, edit: PropertyEdit, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.edit_properties(&id, &edit, jiff::Timestamp::now()) {
            Ok(_) => self.data.ideas.properties.manage = self.manage_dialog(&id),
            Err(problem) => {
                if let Some(dialog) = self.data.ideas.properties.manage.as_mut() {
                    dialog.problem = Some(problem_text(&problem));
                }
            }
        }
        if matches!(edit, PropertyEdit::Remove(_)) && self.data.ideas.properties.manage.as_ref().is_some_and(|dialog| dialog.problem.is_none()) {
            self.notify_data(tr("properties.toast.removed"), window, cx);
        }
    }

    /// Closes the picker (back to the manage sheet under it), else the manage sheet.
    fn close_property_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.data.ideas.properties.picker.take().is_some() {
            self.clear_property_fields(window, cx);
        } else {
            self.data.ideas.properties.manage = None;
        }
    }

    pub(super) fn clear_property_fields(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for field in self.data.inputs.ideas.properties.all().map(Clone::clone) {
            field.update(cx, |field, cx| field.set_value("", window, cx));
        }
    }
}
