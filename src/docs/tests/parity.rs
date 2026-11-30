//! The app shows what the site shows: every heading, picture and card written on a page is in
//! the page the app draws, and every picture it names exists.

use crate::docs::bundle::text;
use crate::docs::library::library;
use crate::docs::model::Block;
use crate::docs::{Card, Page};

const ART_ROOT: &str = "assets/illustrations";

/// The lines of `source` outside code.
fn prose(source: &str) -> Vec<&str> {
    let mut fence = 0;
    let mut out = Vec::new();
    for line in source.lines() {
        let run = line.trim_start().chars().take_while(|c| *c == '`').count();
        match (fence, run) {
            (0, 3..) => fence = run,
            (0, _) => out.push(line),
            (open, close) if close >= open && line.trim().len() == close => fence = 0,
            _ => {}
        }
    }
    out
}

fn written(source: &str, what: &str) -> usize {
    prose(source).iter().map(|line| line.split('`').step_by(2).map(|part| part.matches(what).count()).sum::<usize>()).sum()
}

/// How many blocks of `page` (nested ones included) `count` counts.
fn drawn(blocks: &[Block], count: &dyn Fn(&Block) -> usize) -> usize {
    blocks.iter().map(|block| count(block) + block.children().into_iter().map(|inner| drawn(inner, count)).sum::<usize>()).sum()
}

fn cards(blocks: &[Block]) -> Vec<&Card> {
    blocks.iter().flat_map(|block| if let Block::Cards { cards, .. } = block { cards.iter().collect() } else { block.children().into_iter().flat_map(|inner| cards(inner)).collect::<Vec<_>>() }).collect()
}

fn shots(block: &Block) -> usize {
    match block {
        Block::Screenshot(_) => 1,
        Block::ScreenshotGrid { shots, .. } => shots.len(),
        _ => 0,
    }
}

fn pictures(page: &Page) -> Vec<String> {
    fn own(blocks: &[Block], out: &mut Vec<String>) {
        for block in blocks {
            if let Block::Illustration { key, .. } = block {
                out.push(key.clone());
            }
            block.children().into_iter().for_each(|inner| own(inner, out));
        }
    }
    let mut all: Vec<String> = page.illustration.iter().cloned().chain(cards(&page.blocks).into_iter().filter_map(|card| card.art.clone())).collect();
    own(&page.blocks, &mut all);
    all
}

#[test]
fn every_heading_picture_and_card_of_the_site_is_drawn() {
    for meta in library().pages() {
        let (source, page) = (text(&meta.file).expect("a page"), library().page(&meta.slug).expect("a page"));
        let headings = prose(&source).iter().filter(|line| line.trim_start().starts_with("## ") || line.trim_start().starts_with("### ")).count();
        assert_eq!(drawn(&page.blocks, &|block| usize::from(matches!(block, Block::Heading { .. }))), headings, "{}: headings", meta.file);
        assert_eq!(drawn(&page.blocks, &shots), written(&source, "<Screenshot "), "{}: captures", meta.file);
        let expected = written(&source, "<NextStep ") + written(&source, "<FeatureCard ") + written(&source, "<Card ");
        assert_eq!(cards(&page.blocks).len(), expected, "{}: cards", meta.file);
        let versions = written(&source, "<Download") - written(&source, "</Download");
        assert_eq!(drawn(&page.blocks, &|block| usize::from(matches!(block, Block::Version))), versions + written(&source, "</Download"), "{}: downloads", meta.file);
    }
}

#[test]
fn every_page_has_a_level_and_a_picture_and_every_picture_exists() {
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        assert!(page.level.is_some() && page.illustration.is_some(), "{} names no level or picture", meta.file);
        for key in pictures(&page) {
            assert!(std::path::Path::new(&format!("{ART_ROOT}/{key}.svg")).is_file(), "{}: no illustration {key}", meta.file);
        }
    }
}

#[test]
fn cards_that_name_a_page_carry_its_words() {
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        let bare: Vec<_> = cards(&page.blocks).into_iter().filter(|card| card.title.is_empty() || card.description.is_empty()).map(|card| card.link.as_ref().map(|link| link.href.clone())).collect();
        assert!(bare.is_empty(), "{}: {bare:?}", meta.file);
    }
}
