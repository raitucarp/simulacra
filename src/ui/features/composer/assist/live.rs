//! Live tokens: every finished mention, tag and link the caret is not on is an atomic token,
//! coloured (or, for a link, shown as the linked post's opening words) while the rest is typed.

use super::{AssistSources, ComposeAssist, LINK_TOKEN, MENTION_TOKEN, TAG_TOKEN};
use crate::domain::compose::assist::{settled_spans, TriggerKind};
use gpui_kit::component::input::{InlineToken, InputContent};
use gpui_kit::*;

impl ComposeAssist {
    /// Re-derives the live tokens from the text: every finished mention, tag and link the
    /// caret is not on.
    pub(super) fn refresh_tokens(&mut self, cx: &mut Context<Self>) {
        let (text, selection) = {
            let state = self.input.read(cx);
            (state.value(), state.selected_range())
        };
        let source = cx.try_global::<AssistSources>().map(|sources| sources.0.clone());
        let mut content = InputContent::new(text.clone());
        for span in settled_spans(&text, &[selection.start, selection.end]) {
            let written = &text[span.range.clone()];
            let (prefix, label) = match span.kind {
                TriggerKind::Mention => (MENTION_TOKEN, written.to_string()),
                TriggerKind::Hashtag => (TAG_TOKEN, written.to_string()),
                TriggerKind::Link => (LINK_TOKEN, source.as_ref().and_then(|source| source.link_label(&span.target, cx)).unwrap_or_else(|| written.to_string())),
            };
            let token = InlineToken::new(format!("{prefix}{}", span.target), written.to_string()).with_label(label);
            if let Ok(next) = content.clone().with_token(span.range, token) {
                content = next;
            }
        }
        // Refused only mid-composition (IME) or for a selection a token would split: the next
        // edit derives them again.
        self.input.update(cx, |state, cx| state.set_tokens(content, cx).ok());
    }
}
