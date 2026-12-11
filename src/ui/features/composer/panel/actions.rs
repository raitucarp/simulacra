//! Composer modal panel actions: attachment subscriptions, clearing, and the link and
//! typed-path inputs (attached images live in `media`, submitting in `submit`).

use super::ComposerModalPanel;
use crate::ui::components::pick_image_paths;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use rust_i18n::t;

impl ComposerModalPanel {
    /// Re-renders when the attachment inputs change; Enter in the image path field attaches it.
    pub(super) fn subscribe(&self, window: &mut Window, cx: &mut Context<Self>) -> Vec<Subscription> {
        let link = cx.subscribe(&self.link_input, notify_on_change);
        let image = cx.subscribe(&self.image_input, notify_on_change);
        let enter = cx.subscribe_in(&self.image_input, window, Self::on_image_path_event);
        let schedule = cx.subscribe(&self.schedule.input, notify_on_change);
        let symbols = cx.subscribe(&self.symbols.search, notify_on_change);
        let [password, repeat, note, search] = [&self.lock.password, &self.lock.repeat, &self.feeling.note, &self.feeling.search].map(|input| cx.subscribe(input, notify_on_change)); // X3: the strength meter; M2: the feeling bar
        let changes = cx.observe_self(Self::on_change); // U-02: any change starts the autosave clock
        vec![link, image, enter, schedule, symbols, password, repeat, note, search, changes]
    }

    /// Attaches the typed image path on Enter and empties the field.
    fn on_image_path_event(&mut self, _: &Entity<InputState>, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::Change) {
            self.error = None; // a corrected path takes its notice away
        }
        if !matches!(event, InputEvent::PressEnter { .. }) {
            return;
        }
        if let Some(path) = self.typed_image(cx) {
            self.image_input.update(cx, |state, cx| state.set_value("", window, cx));
            self.attach_paths(vec![std::path::PathBuf::from(path)], window, cx);
        } else if self.typed_image_missing(cx) {
            self.error = Some(t!("composer.image_path_missing").to_string()); // U-06: said, not dropped
            cx.notify();
        }
    }

    /// Resets to one empty draft and clears attachments and errors (the mode is kept).
    pub(super) fn clear(&mut self, window: &mut Window, cx: &mut App) {
        self.is_link_input_open = false;
        self.is_image_input_open = false;
        (self.preview, self.free.on) = (false, false);
        self.tint = None;
        self.images.clear();
        self.files.attached.clear(); // L12
        (self.session, self.pending_images, self.files.pending) = (self.session + 1, 0, 0); // what is still being read in belongs to the old composition
        self.error = None;
        for input in [&self.link_input, &self.image_input] {
            input.update(cx, |state, cx| state.set_value("", window, cx));
        }
        self.drafts.truncate(1);
        self.reset_atomic_hint();
        self.reset_readability();
        self.reset_schedule(window, cx);
        self.reset_symbols(window, cx);
        self.reset_version(window, cx);
        self.reset_lock(window, cx); // X3
        self.reset_feeling(window, cx); // M2
        if let Some(first) = self.drafts.first() {
            first.input.update(cx, |state, cx| state.set_value("", window, cx));
        }
        self.mark_pristine(cx); // U-01
    }

    /// Shows or hides the link input, focusing it when shown.
    pub(super) fn toggle_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_link_input_open = !self.is_link_input_open;
        if self.is_link_input_open {
            self.link_input.update(cx, |st, cx| st.focus(window, cx));
        }
        cx.notify();
    }

    /// Shows or hides the image path input, focusing it when shown.
    pub(super) fn toggle_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_image_input_open = !self.is_image_input_open;
        if self.is_image_input_open {
            self.image_input.update(cx, |st, cx| st.focus(window, cx));
        }
        cx.notify();
    }

    /// Opens a native file dialog and attaches the chosen images (several at once).
    pub(super) fn pick_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = t!("composer.pick_image_title").to_string();
        cx.spawn_in(window, async move |entity, cx| {
            let paths = pick_image_paths(&title).await;
            let _ = entity.update_in(cx, |this, window, cx| this.attach_paths(paths, window, cx));
        })
        .detach();
    }

    /// Clears the typed image path and hides its input.
    pub(super) fn clear_image(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.is_image_input_open = false;
        self.image_input.update(cx, |st, cx| st.set_value("", window, cx));
        cx.notify();
    }

    /// Clears and hides the link input.
    pub(super) fn clear_link(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.link_input.update(cx, |st, cx| st.set_value("", window, cx));
        self.is_link_input_open = false;
        cx.notify();
    }
}

fn notify_on_change(
    _: &mut ComposerModalPanel,
    _: Entity<InputState>,
    event: &InputEvent,
    cx: &mut Context<ComposerModalPanel>,
) {
    if matches!(event, InputEvent::Change) {
        cx.notify();
    }
}
