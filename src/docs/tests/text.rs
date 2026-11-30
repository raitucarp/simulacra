//! Frontmatter, anchors and pages.

use crate::docs::frontmatter::{split, Frontmatter};
use crate::docs::page::Page;
use crate::docs::slug::{slug, Slugger};

#[test]
fn frontmatter_is_read_and_taken_off() {
    let (matter, body) = split("---\ntitle: \"A \\\"b\\\"\"\ndescription: One: two\nicon: Book\nother: x\n---\n\nBody\n---\n");
    assert_eq!(matter, Frontmatter { title: "A \"b\"".into(), description: "One: two".into(), icon: Some("Book".into()), ..Frontmatter::default() });
    assert_eq!(body, "\nBody\n---\n");
    assert_eq!(split("No matter").1, "No matter");
    assert_eq!(split("---\ntitle: 'it''s'\n---").0.title, "it's");
}

#[test]
fn anchors_match_the_site_s() {
    assert_eq!(slug("Ctrl on Windows and Linux, ⌘ on macOS"), "ctrl-on-windows-and-linux--on-macos");
    assert_eq!(slug("What's new in `v0.2`?"), "whats-new-in-v02");
    assert_eq!(slug("Café & co_op - x"), "café--co_op---x");
    let mut slugger = Slugger::default();
    assert_eq!([slugger.next("A"), slugger.next("A"), slugger.next("A"), slugger.next("A-1")], ["a", "a-1", "a-2", "a-1-1"]);
}

#[test]
fn pages_list_their_headings_and_number_their_links() {
    let source = "---\ntitle: T\n---\n# One\n## Two [x](/docs/a)\n\n- [b](/docs/b)\n\n| [c](/docs/c) |\n|---|\n| [d](/docs/d) |\n\n<Cards>\n<Card title=\"e\" href=\"/docs/e\" />\n</Cards>\n\n[f](#two-x)\n\n##### Five";
    let page = Page::parse("p", source, false);
    assert_eq!(page.links, ["/docs/a", "/docs/b", "/docs/c", "/docs/d", "/docs/e", "#two-x"]);
    assert_eq!(page.toc.iter().map(|entry| (entry.level, entry.anchor.as_str())).collect::<Vec<_>>(), vec![(2, "two-x")], "levels two to four");
    assert!(page.has_anchor("five") && page.has_anchor("") && !page.has_anchor("six"));
}
