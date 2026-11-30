//! Block components, and the guard that the site uses none the app cannot draw.

use super::{blocks, paragraphs};
use crate::docs::components::{is_known, DEGRADES, DRAWN};
use crate::docs::library::library;
use crate::docs::model::{Block, CalloutKind, ShotSize};
use crate::docs::parse::{parse, tag_at};
use std::collections::BTreeMap;

#[test]
fn steps_hold_their_headings_and_code() {
    let found = blocks("<Steps>\n<Step>\n### Run `it`\n\n```html\n</Step>\n```\n</Step>\n<Step>\nText.\n</Step>\n</Steps>\n\nafter");
    let Block::Steps(steps) = &found[0] else { panic!("steps: {found:?}") };
    assert_eq!(steps.len(), 2);
    assert!(matches!(&steps[0][0], Block::Heading { anchor, .. } if anchor == "run-it"));
    assert!(matches!(&steps[0][1], Block::Code { code, .. } if code == "</Step>"), "a tag shown in code closes nothing");
    assert_eq!(paragraphs(&steps[1]), vec!["Text."]);
    assert_eq!(paragraphs(&found), vec!["after"]);
}

#[test]
fn tabs_take_their_labels_from_either_place() {
    let found = blocks("<Tabs items={['Windows', 'macOS']}>\n<Tab value=\"Windows\">\none\n</Tab>\n<Tab>\ntwo\n</Tab>\n</Tabs>");
    let Block::Tabs(panels) = &found[0] else { panic!("tabs") };
    assert_eq!(panels.iter().map(|(label, inner)| (label.as_str(), paragraphs(inner).join(""))).collect::<Vec<_>>(), vec![("Windows", "one".to_string()), ("macOS", "two".to_string())]);
}

#[test]
fn cards_callouts_and_accordions() {
    let found = blocks("<Cards>\n  <Card title=\"A\" href=\"/docs/x\" description=\"About <UiLabel>A</UiLabel>.\" />\n  <Card title=\"B\">body</Card>\n</Cards>\n<Callout type=\"warn\" title=\"Careful\">\n  Text.\n</Callout>\n<Accordions>\n<Accordion title=\"Why\">\nBecause.\n</Accordion>\n</Accordions>");
    let Block::Cards { cards, .. } = &found[0] else { panic!("cards") };
    assert_eq!(cards[0].description.plain(), "About A.");
    assert_eq!(cards[0].link.as_ref().map(|link| link.href.as_str()), Some("/docs/x"));
    assert_eq!((cards[1].description.plain().as_str(), cards[1].link.is_none()), ("body", true));
    let Block::Callout { kind, title, blocks: inner } = &found[1] else { panic!("callout") };
    assert_eq!((*kind, title.as_deref(), paragraphs(inner)), (CalloutKind::Warn, Some("Careful"), vec!["Text.".to_string()]));
    assert!(matches!(&found[2], Block::Accordions(sections) if sections[0].0 == "Why" && paragraphs(&sections[0].1) == ["Because."]));
}

#[test]
fn captures_grids_illustrations_and_files() {
    let found = blocks("<ScreenshotGrid cols={3}>\n<Screenshot id=\"a\" alt=\"A > B\" size=\"sm\" />\n<Screenshot\n  id=\"b\"\n  alt=\"B\"\n/>\n</ScreenshotGrid>\n<Illustration id=\"spot/reading\" alt=\"An owl\" />\n<Files>\n  <Folder name=\"x\" defaultOpen>\n    <File name=\"y.db\" />\n  </Folder>\n</Files>");
    let Block::ScreenshotGrid { cols, shots } = &found[0] else { panic!("grid") };
    assert_eq!((*cols, shots.len(), shots[0].size, shots[0].alt.as_str(), shots[1].id.as_str()), (3, 2, Some(ShotSize::Small), "A > B", "b"));
    assert!(matches!(&found[1], Block::Illustration { key, alt, .. } if key == "spot/reading" && alt == "An owl"));
    let Block::Files(files) = &found[2] else { panic!("files") };
    assert_eq!(files[0].children.as_ref().map(|children| children[0].name.as_str()), Some("y.db"));
}

#[test]
fn unknown_components_degrade_to_their_children_and_are_named() {
    let parsed = parse("<Wrapper>\n\n## Inside\n\nText.\n\n<Widget />\n</Wrapper>\n\nafter", false);
    assert!(matches!(parsed.blocks[0], Block::Heading { .. }));
    assert_eq!(paragraphs(&parsed.blocks), vec!["Text.", "after"]);
    assert_eq!(parsed.unknown.iter().map(String::as_str).collect::<Vec<_>>(), vec!["Widget", "Wrapper"]);
}

#[test]
fn parts_on_their_own_still_show() {
    let found = blocks("<Step>\nalone\n</Step>\n<Card title=\"A\" />\n<Accordion title=\"T\">x</Accordion>\n<File name=\"f\" />");
    assert_eq!(paragraphs(&found), vec!["alone"]);
    assert!(matches!((&found[1], &found[2], &found[3]), (Block::Cards { .. }, Block::Accordions(_), Block::Files(_))));
}

/// Every component written on a page, outside code: `name → pages`.
fn components_used() -> BTreeMap<String, Vec<String>> {
    let mut used: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for meta in library().pages() {
        let source = crate::docs::bundle::text(&meta.file).expect("a page");
        for name in tags_outside_code(&source) {
            let pages = used.entry(name).or_default();
            if pages.last() != Some(&meta.file) {
                pages.push(meta.file.clone());
            }
        }
    }
    used
}

/// Names of capitalized tags, read without the parser (so a tag it mistakes for text counts).
fn tags_outside_code(source: &str) -> Vec<String> {
    let mut fence: Option<String> = None;
    let mut names = Vec::new();
    for line in source.lines() {
        let run: String = line.trim_start().chars().take_while(|c| *c == '`').collect();
        match &fence {
            Some(open) if run.len() >= open.len() && line.trim() == run => fence = None,
            Some(_) => {}
            None if run.len() >= 3 => fence = Some(run),
            None => {
                let outside = line.split('`').step_by(2).collect::<Vec<_>>().join(" ");
                names.extend(outside.match_indices('<').filter_map(|(at, _)| tag_at(&outside, at).map(|tag| tag.name.to_string()).or_else(|| opened(&outside[at + 1..]))));
            }
        }
    }
    names.retain(|name| name.starts_with(char::is_uppercase));
    names
}

/// The name of a tag that goes on over the next lines.
fn opened(rest: &str) -> Option<String> {
    let name: String = rest.chars().take_while(|c| c.is_alphanumeric()).collect();
    (!name.is_empty()).then_some(name)
}

#[test]
fn the_app_knows_every_component_the_site_uses() {
    let unknown: Vec<_> = components_used().into_iter().filter(|(name, _)| !is_known(name)).collect();
    assert!(unknown.is_empty(), "draw these in src/docs/parse/flow.rs (or allow-list them in src/docs/components.rs): {unknown:?}");
}

#[test]
fn every_page_parses_without_unknown_components() {
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("the page parses");
        assert!(!page.title.is_empty(), "{} has no title", meta.file);
        assert!(!page.blocks.is_empty(), "{} is empty", meta.file);
        let unknown: Vec<_> = page.unknown.iter().filter(|name| !DEGRADES.iter().any(|(known, _)| known == name)).collect();
        assert!(unknown.is_empty(), "{}: {unknown:?}", meta.file);
    }
}

#[test]
fn components_listed_as_drawn_are_drawn() {
    for name in DRAWN {
        let parsed = parse(&format!("<{name} title=\"t\" name=\"n\" id=\"i\" keys=\"A\">x</{name}>"), false);
        assert!(parsed.unknown.is_empty(), "{name} is listed as drawn, but the parser does not know it");
    }
    for (name, reason) in DEGRADES {
        assert!(!DRAWN.contains(name) && !reason.is_empty(), "{name}");
    }
}
