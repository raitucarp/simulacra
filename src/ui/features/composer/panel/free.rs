//! Free compose state (T2): the first editor holds the whole text; each line becomes a post
//! when the thread is posted. Turning it on joins the thread's posts into lines; turning it
//! off splits the lines back into one editor per post. When that would change the thread's
//! shape (a post with line breaks becoming several, a nested reply joining the main thread)
//! the composer asks first (U-06).

use super::super::assist::link_labels;
use super::super::free_compose::{FreeComposeView, SplitLine};
use super::ComposerModalPanel;
use crate::domain::compose::{compose_lines, read_shorthand, split_line};
use crate::ui::feedback::{request_dismiss, DiscardPrompt, DismissFn};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// Whether switching free compose (now `on` or off) would change how `texts` split into posts.
pub(super) fn restructures(on: bool, texts: &[String]) -> bool {
    if on {
        return texts.first().is_some_and(|text| compose_lines(text).iter().any(|line| line.depth > 0));
    }
    texts.iter().map(|text| text.trim()).filter(|text| !text.is_empty()).any(|text| {
        let lines = compose_lines(text);
        lines.len() != 1 || lines[0].text != text
    })
}

impl ComposerModalPanel {
    /// Switches free compose on or off (never while editing a post), asking first when the
    /// switch would reshape the thread.
    pub(super) fn toggle_free(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_editing() {
            return;
        }
        let texts: Vec<String> = self.drafts.iter().map(|slot| slot.input.read(cx).value().to_string()).collect();
        let reshapes = restructures(self.free.on, &texts);
        let desc = if self.free.on { t!("composer.free_reshape.desc_off") } else { t!("composer.free_reshape.desc_on") }.to_string();
        let prompt = DiscardPrompt { title: t!("composer.free_reshape.title").to_string(), description: desc, discard: t!("composer.free_reshape.ok").to_string(), keep: t!("composer.free_reshape.keep").to_string() };
        let panel = cx.entity().downgrade();
        let switch: DismissFn = Rc::new(move |window, cx| {
            let _ = panel.update(cx, |panel, cx| panel.switch_free(window, cx));
        });
        if !reshapes {
            return self.switch_free(window, cx);
        }
        request_dismiss(true, prompt, switch, window, cx);
    }

    fn switch_free(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let first = self.drafts.first().map(|slot| slot.input.read(cx).value().to_string()).unwrap_or_default();
        if self.free.on {
            self.free.on = false;
            let posts: Vec<String> = compose_lines(&first).into_iter().map(|line| line.text).collect();
            self.replace_draft(0, if posts.is_empty() { vec![String::new()] } else { posts }, window, cx);
            return;
        }
        let joined = self.drafts.iter().map(|slot| slot.input.read(cx).value().trim().to_string()).filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n");
        self.drafts.truncate(1);
        self.free.on = true;
        if let Some(input) = self.drafts.first().map(|slot| slot.input.clone()) {
            input.update(cx, |state, cx| state.set_value(joined, window, cx));
        }
        self.focus_draft(0, window, cx);
        cx.notify();
    }

    /// The posts the free text makes, in thread order.
    pub(super) fn free_texts(&self, cx: &App) -> Vec<String> {
        let text = self.drafts.first().map(|slot| slot.input.read(cx).value().to_string()).unwrap_or_default();
        compose_lines(&text).into_iter().map(|line| line.text).collect()
    }

    /// The draft each post of the free text replies to (T4); empty unless composing freely.
    pub(super) fn free_parents(&self, cx: &App) -> Vec<Option<usize>> {
        let text = self.drafts.first().filter(|_| self.free.on).map(|slot| slot.input.read(cx).value().to_string()).unwrap_or_default();
        compose_lines(&text).into_iter().map(|line| line.parent).collect()
    }

    /// The preview of the split while composing freely.
    pub(super) fn free_view(&self, cx: &mut Context<Self>) -> Option<FreeComposeView> {
        if !self.free.on {
            return None;
        }
        let text = self.drafts.first().map(|slot| slot.input.read(cx).value().to_string())?;
        let entity = cx.entity();
        let on_split: SplitLine = Rc::new(move |line, window, cx| entity.update(cx, |this, cx| this.split_free_line(line, window, cx)));
        let lines = if self.free.shorthand { read_shorthand(compose_lines(&text)) } else { compose_lines(&text) }; // T5
        let labels = link_labels(lines.iter().map(|line| line.text.as_str()), cx); // a link reads as in the editor
        Some(FreeComposeView { lines, on_split, labels, limit: self.post_limit() })
    }

    /// Cuts the free compose line `line` into lines that each fit a post (T3).
    pub(super) fn split_free_line(&mut self, line: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(input) = self.drafts.first().map(|slot| slot.input.clone()) else { return };
        let text = split_line(input.read(cx).value().as_ref(), line, self.post_limit());
        input.update(cx, |state, cx| state.set_value(text, window, cx));
        cx.notify();
    }
}

/// Whether the composer composes freely, and whether a line's leading markers become its
/// post's symbols (T5: symbol shorthand, from Settings › Writing).
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct FreeCompose {
    pub on: bool,
    pub shorthand: bool,
}

impl ComposerModalPanel {
    /// Follows the symbol shorthand setting in the preview of the split (T5).
    pub fn set_shorthand(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.free.shorthand != on {
            self.free.shorthand = on;
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::restructures;

    fn texts(texts: &[&str]) -> Vec<String> {
        texts.iter().map(|text| text.to_string()).collect()
    }

    #[test]
    fn the_switch_asks_only_when_the_thread_would_change_shape() {
        assert!(!restructures(false, &texts(&["One post", "", "Another"])), "one line each: nothing changes");
        assert!(restructures(false, &texts(&["A post\nwith two lines"])), "it would become two posts");
        assert!(!restructures(true, &texts(&["One\nTwo"])), "lines become posts as they are");
        assert!(restructures(true, &texts(&["One\n  - a reply"])), "the reply would join the main thread");
    }
}
