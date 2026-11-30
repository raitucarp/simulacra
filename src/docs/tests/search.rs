//! The word index over the real pages.

use crate::docs::library::library;
use crate::docs::page::Page;
use crate::docs::search::{marks, sections_of, shared, snippet, DocsIndex};

fn index() -> &'static DocsIndex {
    shared()
}

#[test]
fn pages_split_into_the_sections_under_their_headings() {
    let page = Page::parse("p", "---\ntitle: Page\ndescription: About it.\n---\nIntro.\n\n## One\nText.\n\n<Steps>\n<Step>\n### Two\nStep text.\n</Step>\n</Steps>\n", false);
    let sections: Vec<(Option<String>, String)> = sections_of(&page).into_iter().map(|s| (s.anchor, s.text)).collect();
    assert_eq!(sections, vec![(None, "About it. Intro.".into()), (Some("one".into()), "Text.".into()), (Some("two".into()), "Step text.".into())]);
}

#[test]
fn titles_count_more_than_the_text() {
    let hits = index().search("custom themes", 5);
    assert_eq!(hits.first().map(|hit| hit.slug.as_str()), Some("guides/appearance/custom-themes"), "{hits:?}");
    let hits = index().search("encrypted snapshot passphrase", 5);
    assert_eq!(hits.first().map(|hit| hit.slug.as_str()), Some("guides/data/snapshots"), "{hits:?}");
}

#[test]
fn the_last_word_is_completed_while_it_is_typed() {
    let hits = index().search("wikili", 10);
    assert!(!hits.is_empty(), "wikili finds wikilink pages");
    assert!(hits.iter().any(|hit| hit.snippet.marks.iter().any(|range| hit.snippet.text[range.clone()].to_lowercase().starts_with("wikili"))));
    assert!(index().search("wikili ", 10).is_empty(), "a finished word is matched whole");
}

#[test]
fn results_are_bounded_and_lead_to_real_sections() {
    let hits = index().search("post", 40);
    assert!(hits.len() <= 40 && !hits.is_empty());
    for hit in &hits {
        let page = library().page(&hit.slug).expect("a page");
        assert!(page.has_anchor(hit.anchor.as_deref().unwrap_or_default()), "{hit:?}");
        assert!(hits.iter().filter(|other| other.slug == hit.slug).count() <= 3);
    }
    assert!(index().search("", 10).is_empty() && index().search("zzzzqqq", 10).is_empty());
    assert!(index().len() > library().order().len());
}

#[test]
fn snippets_start_near_the_match_and_mark_whole_words() {
    let words = vec!["vault".to_string()];
    assert_eq!(marks("Vaults and a VAULT.", &words), vec![13..18]);
    let long = format!("{} the vault holds {}", "word ".repeat(60), "tail ".repeat(60));
    let passage = snippet(&long, &words);
    assert!(passage.text.starts_with('…') && passage.text.ends_with('…'), "{}", passage.text);
    assert_eq!(passage.marks.iter().map(|range| &passage.text[range.clone()]).collect::<Vec<_>>(), vec!["vault"]);
    assert!(passage.text.chars().count() < 200);
    assert_eq!(snippet("no match", &words).text, "no match");
}
