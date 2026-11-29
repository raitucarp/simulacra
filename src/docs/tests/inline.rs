//! Inline content and the styled text made of it.

use crate::docs::parse::parse_inline;
use crate::docs::rich::{BoxKind, Rich};

fn rich(text: &str) -> Rich {
    parse_inline(text, false)
}

/// The text of the spans for which `pick` holds.
fn spans(rich: &Rich, pick: impl Fn(&crate::docs::RichStyle) -> bool) -> Vec<String> {
    rich.spans.iter().filter(|span| pick(&span.style)).map(|span| rich.text[span.range.clone()].trim_matches('\u{202f}').to_string()).collect()
}

fn boxes(rich: &Rich) -> Vec<(BoxKind, String)> {
    rich.boxes.iter().map(|(range, kind)| (*kind, rich.text[range.clone()].trim_matches('\u{202f}').replace('\u{a0}', " "))).collect()
}

#[test]
fn emphasis_strong_and_strike_nest() {
    let text = rich("a *b* **c *d*** _e_ ~~f~~ snake_case_name 2 * 3 * 4");
    assert_eq!(text.plain(), "a b c d e f snake_case_name 2 * 3 * 4");
    assert_eq!(spans(&text, |style| style.bold), vec!["c ", "d"]);
    assert_eq!(spans(&text, |style| style.italic), vec!["b", "d", "e"]);
    assert_eq!(spans(&text, |style| style.strike), vec!["f"]);
}

#[test]
fn code_spans_keep_their_text() {
    let text = rich("`` a ` b `` and `*x*` and `<you>` and `\\*`");
    assert_eq!(boxes(&text), vec![(BoxKind::Code, "a ` b".into()), (BoxKind::Code, "*x*".into()), (BoxKind::Code, "<you>".into()), (BoxKind::Code, "\\*".into())]);
}

#[test]
fn links_cover_their_label_and_keep_their_target() {
    let text = rich("see [the **composer**](/docs/guides/composer#marks \"t\") or https://rustup.rs.");
    assert_eq!(text.plain(), "see the composer or https://rustup.rs.");
    let links: Vec<(&str, &str)> = text.links.iter().map(|link| (&text.text[link.range.clone()], link.href.as_str())).collect();
    assert_eq!(links, vec![("the composer", "/docs/guides/composer#marks"), ("https://rustup.rs", "https://rustup.rs")]);
    assert_eq!(spans(&text, |style| style.bold && style.link), vec!["composer"]);
}

#[test]
fn labels_keys_and_chords_are_boxes() {
    let text = rich("Press <Kbd>Esc</Kbd> or <Shortcut keys=\"Ctrl+Shift+P\" />, then <UiLabel>Save &amp; Apply</UiLabel>.");
    assert_eq!(
        boxes(&text),
        vec![(BoxKind::Key, "Esc".into()), (BoxKind::Key, "Ctrl".into()), (BoxKind::Key, "Shift".into()), (BoxKind::Key, "P".into()), (BoxKind::Label, "Save & Apply".into())]
    );
}

#[test]
fn chords_follow_the_system_unless_told_not_to() {
    let mac = parse_inline("<Shortcut keys=\"Ctrl+K\" /> <Shortcut keys=\"Ctrl+Y\" mac={false} />", true);
    assert_eq!(boxes(&mac).into_iter().map(|(_, key)| key).collect::<Vec<_>>(), vec!["⌘", "K", "Ctrl", "Y"]);
}

#[test]
fn unknown_components_give_their_children() {
    let text = rich("a <Mystery tone=\"x\">b **c**</Mystery> d<br/>e");
    assert_eq!(text.plain(), "a b c d\ne");
    assert_eq!(spans(&text, |style| style.bold), vec!["c"]);
}

#[test]
fn escapes_entities_and_expressions() {
    assert_eq!(rich("\\*a\\* &lt;b&gt; &#8594; {'{'}c C:\\Users").plain(), "*a* <b> → {c C:\\Users");
    assert_eq!(rich("fish & chips; R&D").plain(), "fish & chips; R&D");
}

#[test]
fn labels_inside_strong_text_stay_boxes() {
    let text = rich("**<UiLabel>Tasks</UiLabel> and more**");
    assert_eq!(boxes(&text), vec![(BoxKind::Label, "Tasks".into())]);
    assert!(text.spans.iter().all(|span| span.style.bold));
}

#[test]
fn a_label_with_brackets_is_not_a_link() {
    assert_eq!(boxes(&rich("<UiLabel>Link a thought ([[)</UiLabel> inserts `[[`")).len(), 2);
}

#[test]
fn spans_are_ordered_and_never_overlap() {
    let text = rich("a **b [c `d` <UiLabel>e</UiLabel>](x) f** g *h*");
    for pair in text.spans.windows(2) {
        assert!(pair[0].range.end <= pair[1].range.start, "{pair:?}");
    }
    assert!(text.spans.iter().all(|span| text.text.is_char_boundary(span.range.start) && text.text.is_char_boundary(span.range.end)));
}
