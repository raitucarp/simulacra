//! Searching the docs by words: BM25 (the app's in-memory index, also behind the vault search
//! tool) over every section of every page, with the last word matched as the start of a word
//! and the titles counted more than the text.

mod sections;
mod snippet;

pub use sections::{sections_of, Section};
pub use snippet::{marks, snippet, Snippet};

use super::library::Library;
use crate::agent::tools::vault_search::{tokenize, Bm25Index, Chunk};
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// How often a page's and a section's title are counted, next to the text.
const PAGE_TITLE_WEIGHT: usize = 2;
const HEADING_WEIGHT: usize = 4;
/// Most words the last word of a query is completed to.
const MAX_COMPLETIONS: usize = 24;
/// Shortest word completed.
const MIN_COMPLETED: usize = 2;
/// Most sections listed of one page.
const MAX_PER_PAGE: usize = 3;

/// The index of this build's docs, made on first use.
pub fn shared() -> &'static DocsIndex {
    static INDEX: OnceLock<DocsIndex> = OnceLock::new();
    INDEX.get_or_init(|| DocsIndex::of(super::library()))
}

/// The index of one library.
pub struct DocsIndex {
    sections: Vec<Section>,
    bm25: Bm25Index,
    vocabulary: BTreeSet<String>,
}

/// One result.
#[derive(Debug, Clone, PartialEq)]
pub struct DocsHit {
    pub slug: String,
    /// The section's heading anchor (`None` for the top of the page).
    pub anchor: Option<String>,
    pub page_title: String,
    pub heading: Option<String>,
    pub snippet: Snippet,
    pub score: f64,
}

impl DocsIndex {
    /// Indexes every page of `library`.
    pub fn of(library: &Library) -> Self {
        let pages = library.order().iter().filter_map(|slug| library.page(slug));
        let sections: Vec<Section> = pages.flat_map(|page| sections_of(&page)).collect();
        let vocabulary = sections.iter().flat_map(|section| tokenize(&section.weighted_title(1, 1)).into_iter().chain(tokenize(&section.text))).collect();
        let chunks = sections.iter().enumerate().map(|(at, section)| Chunk {
            doc_id: at.to_string(),
            title: section.weighted_title(PAGE_TITLE_WEIGHT, HEADING_WEIGHT),
            ordinal: at,
            text: section.text.clone(),
        });
        Self { bm25: Bm25Index::new(chunks.collect()), sections, vocabulary }
    }

    /// Sections indexed.
    pub fn len(&self) -> usize {
        self.sections.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sections.is_empty()
    }

    /// The `limit` best sections for `query`, best first, at most a few of each page.
    pub fn search(&self, query: &str, limit: usize) -> Vec<DocsHit> {
        let words = self.words(query);
        let mut hits: Vec<DocsHit> = Vec::new();
        for found in self.bm25.search(&words.join(" "), self.sections.len()) {
            let Some(section) = self.sections.get(found.chunk.ordinal) else { continue };
            if hits.iter().filter(|hit| hit.slug == section.slug).count() >= MAX_PER_PAGE {
                continue;
            }
            hits.push(DocsHit {
                slug: section.slug.clone(),
                anchor: section.anchor.clone(),
                page_title: section.page_title.clone(),
                heading: section.heading.clone(),
                snippet: snippet(&section.text, &words),
                score: found.score,
            });
            if hits.len() == limit {
                break;
            }
        }
        hits
    }

    /// The words searched for: those of `query`, the last one also completed.
    fn words(&self, query: &str) -> Vec<String> {
        let mut words = tokenize(query);
        let last = words.last().cloned().filter(|last| last.chars().count() >= MIN_COMPLETED);
        if let Some(last) = last.filter(|_| !query.ends_with(char::is_whitespace)) {
            let completions = self.vocabulary.range(last.clone()..).take_while(|word| word.starts_with(&last)).take(MAX_COMPLETIONS);
            words.extend(completions.cloned());
        }
        words.sort();
        words.dedup();
        words
    }
}
