//! Every kind of node on the bench. The key is persisted in a graph's spec (never rename
//! one) and names its locale keys (`alchemy.node.<key>`) and icon.

use super::family::{Family, Shelf};
use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A kind of node.
    NodeKind {
        // Sources
        Post => "post",
        Thread => "thread",
        Collection => "collection",
        Frame => "frame",
        Search => "search",
        Tag => "tag",
        AgentPosts => "agent_posts",
        Clipboard => "clipboard",
        ConstText => "const_text",
        ConstNumber => "const_number",
        ConstSeed => "const_seed",
        // Dissolve
        Sentences => "sentences",
        Clauses => "clauses",
        Words => "words",
        Lines => "lines",
        Punctuation => "punctuation",
        Ngrams => "ngrams",
        Speakers => "speakers",
        // Coagulate
        Concat => "concat",
        Interleave => "interleave",
        Braid => "braid",
        Weave => "weave",
        Sort => "sort",
        Dedupe => "dedupe",
        // Chance
        Shuffle => "shuffle",
        Sample => "sample",
        Dice => "dice",
        Markov => "markov",
        // Analysis
        WordCount => "word_count",
        Readability => "readability",
        Sentiment => "sentiment",
        Keyness => "keyness",
        Concordance => "concordance",
        Collocations => "collocations",
        Fingerprint => "fingerprint",
        // Theory
        Propp => "propp",
        Greimas => "greimas",
        Genette => "genette",
        Bakhtin => "bakhtin",
        Barthes => "barthes",
        Kristeva => "kristeva",
        // AI
        Summarize => "summarize",
        Continue => "continue",
        AnswerAs => "answer_as",
        Translate => "translate",
        Rewrite => "rewrite",
        // Transmute
        Transmute => "transmute",
        // Output
        NewPost => "new_post",
        ReplyTo => "reply_to",
        ThreadOut => "thread_out",
        AddToCollection => "add_to_collection",
        AddToPublication => "add_to_publication",
        Preview => "preview",
    }
}

impl NodeKind {
    /// The family and shelf this kind sits on.
    pub fn place(self) -> (Family, Shelf) {
        use Family as F;
        use NodeKind::*;
        use Shelf as S;
        match self {
            Post | Thread | AgentPosts => (F::Sources, S::Posts),
            Collection | Frame | Search | Tag | Clipboard => (F::Sources, S::Gathered),
            ConstText | ConstNumber | ConstSeed => (F::Sources, S::Constants),
            Sentences | Clauses | Words | Lines => (F::Dissolve, S::Units),
            Punctuation | Ngrams | Speakers => (F::Dissolve, S::Marks),
            Concat | Interleave | Braid | Weave => (F::Coagulate, S::Joining),
            Sort | Dedupe => (F::Coagulate, S::Ordering),
            Shuffle | Sample | Dice => (F::Chance, S::Drawing),
            Markov => (F::Chance, S::Generating),
            WordCount | Readability | Sentiment | Fingerprint => (F::Analysis, S::Counting),
            Keyness | Concordance | Collocations => (F::Analysis, S::Comparing),
            Propp | Greimas | Genette => (F::Theory, S::Narrative),
            Bakhtin | Barthes | Kristeva => (F::Theory, S::Discourse),
            Summarize | Continue | Rewrite => (F::Ai, S::Writing),
            AnswerAs | Translate => (F::Ai, S::Voicing),
            Transmute => (F::Transmute, S::Operators),
            NewPost | ReplyTo | ThreadOut => (F::Output, S::Publishing),
            AddToCollection | AddToPublication | Preview => (F::Output, S::Keeping),
        }
    }

    /// The family of this kind.
    pub fn family(self) -> Family {
        self.place().0
    }

    /// Whether this kind asks an agent (through the generation queue) rather than running at once.
    pub fn is_ai(self) -> bool {
        self.family() == Family::Ai
    }

    /// Whether this kind reads the library (posts, collections, search) rather than its inputs.
    pub fn is_source(self) -> bool {
        self.family() == Family::Sources
    }

    /// Whether this kind writes something when the graph is run.
    pub fn is_output(self) -> bool {
        self.family() == Family::Output
    }

    /// The kinds on `shelf` of `family`, in menu order (Transmute's operators are listed by
    /// the operator registry instead).
    pub fn on_shelf(family: Family, shelf: Shelf) -> impl Iterator<Item = NodeKind> {
        Self::ALL.iter().copied().filter(move |kind| kind.place() == (family, shelf))
    }
}
