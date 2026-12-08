//! The sockets of each kind of node: its inputs on the left, its outputs on the right.
//! Port keys name locale keys `alchemy.port.<key>`.

use super::kind::NodeKind;
use super::socket::SocketType;

/// One socket of a node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port {
    pub key: &'static str,
    pub ty: SocketType,
}

const fn port(key: &'static str, ty: SocketType) -> Port {
    Port { key, ty }
}

use SocketType as T;

const TEXT: Port = port("text", T::Text);
const OTHER: Port = port("other", T::Text);
const REFERENCE: Port = port("reference", T::Text);
const FRAGMENTS: Port = port("fragments", T::Fragments);
const A: Port = port("a", T::Fragments);
const B: Port = port("b", T::Fragments);
const POSTS: Port = port("posts", T::PostRef);
const NUMBER: Port = port("number", T::Number);
const SEED: Port = port("seed", T::Seed);
const STYLE: Port = port("style", T::Style);
const METRICS: Port = port("metrics", T::Metrics);
const MOOD: Port = port("mood", T::Choice);

const SOURCE_OUT: &[Port] = &[POSTS, TEXT];
const TEXT_ONLY: &[Port] = &[TEXT];
const FRAGMENTS_ONLY: &[Port] = &[FRAGMENTS];
const PAIR: &[Port] = &[A, B];
const LENS_OUT: &[Port] = &[FRAGMENTS, METRICS];
const CHANCE_IN: &[Port] = &[FRAGMENTS, SEED];

impl NodeKind {
    /// The input sockets, top to bottom.
    pub fn inputs(self) -> &'static [Port] {
        use NodeKind::*;
        match self {
            Post | Thread | Collection | Frame | Search | Tag | AgentPosts | Clipboard | ConstText | ConstNumber | ConstSeed => &[],
            Speakers => &[POSTS, TEXT],
            Concat | Interleave | Braid | Weave => PAIR,
            Sort | Dedupe | ThreadOut => FRAGMENTS_ONLY,
            Shuffle | Sample => CHANCE_IN,
            Dice | Markov => &[TEXT, SEED],
            Keyness => &[TEXT, REFERENCE],
            Rewrite => &[TEXT, OTHER],
            _ => TEXT_ONLY,
        }
    }

    /// The output sockets, top to bottom (none on an output node).
    pub fn outputs(self) -> &'static [Port] {
        use NodeKind::*;
        match self {
            Post | Thread | Collection | Frame | Search | Tag | AgentPosts => SOURCE_OUT,
            Clipboard | ConstText | Concat | Markov | Summarize | Continue | AnswerAs | Translate | Rewrite | Transmute => TEXT_ONLY,
            ConstNumber => &[NUMBER],
            ConstSeed => &[SEED],
            Sentences | Clauses | Words | Lines | Punctuation | Ngrams | Speakers => FRAGMENTS_ONLY,
            Interleave | Braid | Weave | Sort | Dedupe | Shuffle | Sample | Dice | Concordance => FRAGMENTS_ONLY,
            WordCount | Keyness | Collocations => &[METRICS],
            Readability => &[NUMBER, METRICS],
            Sentiment => &[NUMBER, MOOD, METRICS],
            Fingerprint => &[STYLE, METRICS],
            Propp | Greimas | Genette | Bakhtin | Barthes => LENS_OUT,
            Kristeva => &[FRAGMENTS, POSTS, METRICS],
            NewPost | ReplyTo | ThreadOut | AddToCollection | AddToPublication | Preview => &[],
        }
    }
}
