//! The icon of every node kind, family and shelf, and the token colour of every socket type
//! and family.

use crate::domain::alchemy::{Family, NodeKind, Shelf, SocketType};
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon as I;
use gpui_kit::Rgba;

/// The icon of a node kind.
pub fn node_icon(kind: NodeKind) -> I {
    use NodeKind::*;
    match kind {
        Post => I::FileText, Thread => I::MessagesSquare, Collection => I::Library, Frame => I::LayoutGrid, Search => I::Search, Tag => I::Hash,
        AgentPosts => I::Bot, Clipboard => I::ClipboardPaste, ConstText => I::Type, ConstNumber => I::Sigma, ConstSeed => I::Sprout,
        Sentences => I::Pilcrow, Clauses => I::Split, Words => I::WholeWord, Lines => I::Rows3, Punctuation => I::TextQuote,
        Ngrams => I::Brackets, Speakers => I::Speech,
        Concat => I::Combine, Interleave => I::ArrowLeftRight, Braid => I::GitMerge, Weave => I::Blend, Sort => I::ArrowDownAZ, Dedupe => I::CopyMinus,
        Shuffle => I::Shuffle, Sample => I::Dice5, Dice => I::Dices, Markov => I::Route,
        WordCount => I::ListOrdered, Readability => I::Gauge, Sentiment => I::HeartPulse, Keyness => I::Telescope,
        Concordance => I::SearchCode, Collocations => I::Link2, Fingerprint => I::Microscope,
        Propp => I::Milestone, Greimas => I::Drama, Genette => I::Hourglass, Bakhtin => I::Theater, Barthes => I::Highlighter, Kristeva => I::Orbit,
        Summarize => I::ChevronsDownUp, Continue => I::PenLine, AnswerAs => I::MessageCircleReply, Translate => I::Languages, Rewrite => I::WandSparkles,
        Transmute => I::FlaskRound,
        NewPost => I::Send, ReplyTo => I::Reply, ThreadOut => I::ListPlus, AddToCollection => I::FolderInput,
        AddToPublication => I::BookOpenText, Preview => I::Eye,
    }
}

/// The icon of a family (its Add menu entry and node headers' badge).
pub fn family_icon(family: Family) -> I {
    match family {
        Family::Sources => I::BookOpen,
        Family::Dissolve => I::TestTubeDiagonal,
        Family::Coagulate => I::Merge,
        Family::Chance => I::Dices,
        Family::Analysis => I::Scale,
        Family::Theory => I::Glasses,
        Family::Ai => I::Sparkles,
        Family::Transmute => I::FlaskConical,
        Family::Output => I::Scroll,
    }
}

/// The icon of a shelf (the Add menu's second level).
pub fn shelf_icon(shelf: Shelf) -> I {
    use Shelf::*;
    match shelf {
        Posts => I::FileText, Gathered => I::Library, Constants => I::Type, Units => I::Pilcrow, Marks => I::TextQuote,
        Joining => I::Combine, Ordering => I::ArrowDownWideNarrow, Drawing => I::Dice5, Generating => I::Route,
        Counting => I::ListOrdered, Comparing => I::GitCompareArrows, Narrative => I::Milestone, Discourse => I::Theater,
        Writing => I::PenLine, Voicing => I::Speech, Operators => I::FlaskRound, Publishing => I::Send, Keeping => I::Archive,
    }
}

/// The colour of a socket type (dots and the links leaving them).
pub fn socket_color(ty: SocketType, theme: &ThemeTokens) -> Rgba {
    match ty {
        SocketType::Text => theme.accent_brand,
        SocketType::Fragments => theme.accent_alt,
        SocketType::PostRef => theme.accent_user,
        SocketType::Number => theme.info,
        SocketType::Choice => theme.warning,
        SocketType::Seed => theme.accent_success,
        SocketType::Style => theme.accent_dialectic,
        SocketType::Metrics => theme.accent_agent,
    }
}

/// The colour of a family (node header strip).
pub fn family_color(family: Family, theme: &ThemeTokens) -> Rgba {
    match family {
        Family::Sources => theme.accent_user,
        Family::Dissolve => theme.tint_sky_border,
        Family::Coagulate => theme.tint_amber_border,
        Family::Chance => theme.tint_violet_border,
        Family::Analysis => theme.info,
        Family::Theory => theme.accent_dialectic,
        Family::Ai => theme.accent_agent,
        Family::Transmute => theme.tint_mint_border,
        Family::Output => theme.accent_success,
    }
}
