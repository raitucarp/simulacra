//! Opening another entry over unsaved text (U-04): a new entry, a template, "Continue" or Edit
//! replace what the editor holds, so while it holds text the entry does not, they ask first:
//! "Keep editing · Discard · Save and open".

use super::JournalPanel;
use crate::ui::feedback::{request_dismiss_or_keep, DiscardPrompt, DismissFn, KeepChoice};
use gpui_kit::{Context, Window};
use rust_i18n::t;
use std::rc::Rc;

/// What opens once the editor may be replaced.
type Open = Rc<dyn Fn(&mut JournalPanel, &mut Window, &mut Context<JournalPanel>)>;

impl JournalPanel {
    /// Runs `open` at once while the editor holds nothing unsaved, else asks first; "Save and
    /// open" saves the entry before `open` runs.
    pub(super) fn replace_editor(&mut self, window: &mut Window, cx: &mut Context<Self>, open: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) {
        if self.unsaved_draft(cx).is_none() {
            return open(self, window, cx);
        }
        let (panel, open): (_, Open) = (cx.entity().downgrade(), Rc::new(open));
        let answer = |save: bool| -> DismissFn {
            let (panel, open) = (panel.clone(), open.clone());
            Rc::new(move |window, cx| {
                let _ = panel.update(cx, |this, cx| {
                    if save {
                        this.save_entry(window, cx);
                    }
                    open(this, window, cx);
                });
            })
        };
        let prompt = DiscardPrompt { description: t!("journal.switch.desc").to_string(), ..DiscardPrompt::default() };
        let keep = KeepChoice { label: t!("journal.switch.save").to_string(), on_keep: answer(true) };
        request_dismiss_or_keep(prompt, keep, answer(false), window, cx);
    }
}
