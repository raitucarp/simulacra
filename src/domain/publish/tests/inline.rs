//! Inline marks and blocks.

use crate::domain::publish::blocks::{blocks_of, Block};
use crate::domain::publish::inline::{escape, plain, to_html};

#[test]
fn marks_become_tags_and_text_is_escaped() {
    assert_eq!(to_html("**bold** and *it* & <b>"), "<strong>bold</strong> and <em>it</em> &amp; &lt;b&gt;");
    assert_eq!(to_html("__u__ `a<b` ||s||"), "<u>u</u> <code>a&lt;b</code> <span class=\"spoiler\">s</span>");
    assert_eq!(to_html("see [[Other post|that]]\nnext"), "see that<br />\nnext");
    assert_eq!(to_html("a * lone star"), "a * lone star");
    assert_eq!(to_html("***both***"), "<strong><em>both</em></strong>");
    assert_eq!(escape("\"q\""), "&quot;q&quot;");
}

#[test]
fn plain_text_drops_the_marks() {
    assert_eq!(plain("**bold** *it* `code` [[Link]] ||s||"), "bold it code Link s");
}

#[test]
fn blocks_are_read_from_post_text() {
    let text = "# Title\n\nOne\ntwo\n\n> quoted\n> more\n- a\n- b\n1. x\n2. y\n```rs\nlet a;\n```\nlast";
    assert_eq!(blocks_of(text), [
        Block::Heading("Title".into()),
        Block::Paragraph("One\ntwo".into()),
        Block::Quote { text: "quoted\nmore".into(), by: None },
        Block::List { ordered: false, items: vec!["a".into(), "b".into()] },
        Block::List { ordered: true, items: vec!["x".into(), "y".into()] },
        Block::Code { lang: "rs".into(), text: "let a;".into() },
        Block::Paragraph("last".into()),
    ]);
    assert_eq!(blocks_of("#tag is not a heading"), [Block::Paragraph("#tag is not a heading".into())]);
    assert!(blocks_of("  \n\n").is_empty());
}
