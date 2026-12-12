//! The Text studio in the shell: opening it on a post (or beside the editor), editing its
//! stack (saved with the post on every change), the lenses and the World tab's edits.

use super::super::studio_host::StudioSession;
use super::super::view::AppView;
use crate::domain::text_ops::lens::world::WorldEntry;
use crate::domain::text_ops::{get, ParamValue};
use crate::domain::PostId;
use crate::ui::features::composer::publish_error_message;
use crate::ui::features::guides::GuideScreen;
use crate::ui::features::text_studio::{StudioEvent, StudioTab};
use gpui_kit::component::input::InputState;
use gpui_kit::*;

impl AppView {
    /// Opens the studio on post `id` at `tab`; `from_editor` when beside the post editor.
    pub(in crate::ui::features::shell) fn open_text_studio(&mut self, id: PostId, tab: StudioTab, from_editor: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.get_post(&id).is_none_or(|post| post.is_locked()) {
            return; // X4: a sealed text never opens
        }
        let studio = self.state.text_studio(&id);
        let world_input = cx.new(|cx| InputState::new(window, cx).placeholder(crate::ui::features::data::tr("studio.world.placeholder")));
        self.studio.open = Some(StudioSession { post: id, tab, studio, lighting: Default::default(), overlay: Default::default(), world_kind: Default::default(), world_input, running: Vec::new(), problem: None, from_editor });
        cx.notify();
    }

    /// Routes one studio event.
    pub(in crate::ui::features::shell) fn on_studio_event(&mut self, event: StudioEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            StudioEvent::Open(id, tab) => return self.open_text_studio(id, tab, false, window, cx),
            StudioEvent::Close => self.studio.open = None,
            StudioEvent::Run(id) => return self.run_studio_stage(id, window, cx),
            StudioEvent::Apply(upto) => return self.apply_text_studio(upto, window, cx),
            StudioEvent::DismissGuide => {
                let keys = self.guides.cards.dismiss(GuideScreen::TextStudio).clone();
                self.state.set_dismissed_guides(&keys);
            }
            StudioEvent::WorldAdd => self.add_world_builder(window, cx),
            StudioEvent::Remove(id) => return self.remove_studio_modifier(id, window, cx), // U-09: with Undo
            event => self.edit_studio(event),
        }
        cx.notify();
    }

    /// The edits that change only the session (and the stack, saved).
    pub(super) fn edit_studio(&mut self, event: StudioEvent) {
        let Some(session) = self.studio.open.as_mut() else { return };
        let stack = &mut session.studio.stack;
        match event {
            StudioEvent::Tab(tab) => return session.tab = tab,
            StudioEvent::Lighting(lighting) => return session.lighting = lighting,
            StudioEvent::Overlay(overlay) => return session.overlay = overlay,
            StudioEvent::WorldKind(kind) => return session.world_kind = kind,
            StudioEvent::Add(key, values) => {
                session.tab = StudioTab::Modifiers;
                add_modifier(stack, key, values)
            }
            StudioEvent::Remove(id) => stack.remove(id),
            StudioEvent::Move(id, step) => {
                stack.move_by(id, step);
            }
            StudioEvent::Toggle(id) => stack.toggle(id),
            StudioEvent::Fold(id) => stack.fold(id),
            StudioEvent::SetParam(id, key, value) => stack.set_param(id, key, value),
            StudioEvent::WorldRemove(kind, text) => session.studio.world.remove(WorldEntry::new(kind, &text)),
            StudioEvent::WorldHold(text) => session.studio.world.toggle_held(&text),
            _ => return,
        }
        self.save_studio();
    }

    /// Adds the World field's words as a builder of the open kind.
    fn add_world_builder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(session) = self.studio.open.as_mut() else { return };
        let text = session.world_input.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        session.studio.world.add(WorldEntry::new(session.world_kind, &text));
        session.world_input.update(cx, |input, cx| input.set_value(String::new(), window, cx));
        self.save_studio();
    }

    /// Saves the open stack with its post, or says why it could not.
    pub(in crate::ui::features::shell) fn save_studio(&mut self) {
        let Some(session) = self.studio.open.as_mut() else { return };
        let saved = self.state.save_text_studio(&session.post, session.studio.clone());
        session.problem = saved.err().map(|err| publish_error_message(&err));
    }
}

/// Pushes operator `key` with `values` over its defaults.
fn add_modifier(stack: &mut crate::domain::text_ops::ModifierStack, key: &str, values: Vec<(&'static str, ParamValue)>) {
    if get(key).is_none() {
        return;
    }
    if let Some(id) = stack.push(key) {
        for (param, value) in values {
            stack.set_param(id, param, value);
        }
    }
}
