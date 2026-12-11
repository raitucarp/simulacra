//! Tokens in read-only text (the free compose preview): mentions and tags coloured as in the
//! editor, and a `[[link]]` shown by the linked post's opening words instead of its id.

use super::AssistSources;
use crate::domain::compose::assist::{live_spans, TriggerKind};
use crate::theme::ThemeTokens;
use gpui_kit::*;
use std::collections::HashMap;
use std::ops::Range;

/// The label of every post linked from `texts`, by its link target.
pub fn link_labels<'a>(texts: impl IntoIterator<Item = &'a str>, cx: &App) -> HashMap<String, String> {
    let Some(source) = cx.try_global::<AssistSources>().map(|sources| sources.0.clone()) else { return HashMap::new() };
    let targets = texts.into_iter().flat_map(live_spans).filter(|span| span.kind == TriggerKind::Link).map(|span| span.target);
    targets.filter_map(|target| source.link_label(&target, cx).map(|label| (target, label))).collect()
}

/// `text` as it reads: each link replaced by its label (when known), with where every token
/// lands in the result and what kind it is.
fn display(text: &str, labels: &HashMap<String, String>) -> (String, Vec<(Range<usize>, TriggerKind)>) {
    let (mut out, mut marks, mut from) = (String::with_capacity(text.len()), Vec::new(), 0);
    for span in live_spans(text) {
        out.push_str(&text[from..span.range.start]);
        let shown = match span.kind {
            TriggerKind::Link => labels.get(&span.target).map_or(&text[span.range.clone()], String::as_str),
            _ => &text[span.range.clone()],
        };
        marks.push((out.len()..out.len() + shown.len(), span.kind));
        out.push_str(shown);
        from = span.range.end;
    }
    out.push_str(&text[from..]);
    (out, marks)
}

/// `text` with its tokens styled as the editor shows them: links in the link colour, mentions in
/// the agent colour, tags in the tag colour.
pub fn styled_tokens(text: &str, labels: &HashMap<String, String>, theme: &ThemeTokens) -> StyledText {
    let (shown, marks) = display(text, labels);
    let style = |kind| HighlightStyle {
        color: Some(match kind { TriggerKind::Link => theme.link_text, TriggerKind::Mention => theme.accent_agent_text, TriggerKind::Hashtag => theme.tag_text }.into()),
        font_weight: Some(FontWeight::MEDIUM),
        ..HighlightStyle::default()
    };
    StyledText::new(shown).with_highlights(marks.into_iter().map(|(range, kind)| (range, style(kind))).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::{display, TriggerKind};
    use std::collections::HashMap;

    #[test]
    fn links_read_by_their_label_and_tokens_are_marked_where_they_land() {
        let labels = HashMap::from([("p1".to_string(), "Morning question…".to_string())]);
        let (shown, marks) = display("ask @ada see [[p1]] #mind", &labels);
        assert_eq!(shown, "ask @ada see Morning question… #mind");
        let kinds: Vec<_> = marks.iter().map(|(range, kind)| (&shown[range.clone()], *kind)).collect();
        assert_eq!(kinds, vec![("@ada", TriggerKind::Mention), ("Morning question…", TriggerKind::Link), ("#mind", TriggerKind::Hashtag)]);
    }

    #[test]
    fn an_unknown_link_keeps_what_was_written() {
        let (shown, marks) = display("see [[gone]]", &HashMap::new());
        assert_eq!(shown, "see [[gone]]");
        assert_eq!(marks, vec![(4..12, TriggerKind::Link)]);
    }
}
