//! The families of the bench, and the shelves inside each that the Add menu nests by.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// A family of nodes. Locale keys `alchemy.family.<key>`; art keys `alchemy_<key>`.
    Family {
        /// Where text comes from: posts, threads, collections, search, the clipboard.
        Sources => "sources",
        /// Solve: split a text into fragments.
        Dissolve => "dissolve",
        /// Coagula: join fragments into something new.
        Coagulate => "coagulate",
        /// Chance operations, each with a seed.
        Chance => "chance",
        /// Measurements of a text.
        Analysis => "analysis",
        /// Lenses from literary theory that annotate a text.
        Theory => "theory",
        /// Work done by an agent through the generation queue.
        Ai => "ai",
        /// The text-operator library.
        Transmute => "transmute",
        /// Where the result goes: new posts, replies, threads, collections.
        Output => "output",
    }
}

keyed_enum! {
    /// A shelf inside a family: the second level of the Add menu. Locale keys
    /// `alchemy.shelf.<key>`.
    Shelf {
        Posts => "posts",
        Gathered => "gathered",
        Constants => "constants",
        Units => "units",
        Marks => "marks",
        Joining => "joining",
        Ordering => "ordering",
        Drawing => "drawing",
        Generating => "generating",
        Counting => "counting",
        Comparing => "comparing",
        Narrative => "narrative",
        Discourse => "discourse",
        Writing => "writing",
        Voicing => "voicing",
        Operators => "operators",
        Publishing => "publishing",
        Keeping => "keeping",
    }
}

impl Family {
    /// The shelves of this family, in menu order.
    pub fn shelves(self) -> &'static [Shelf] {
        use Shelf::*;
        match self {
            Self::Sources => &[Posts, Gathered, Constants],
            Self::Dissolve => &[Units, Marks],
            Self::Coagulate => &[Joining, Ordering],
            Self::Chance => &[Drawing, Generating],
            Self::Analysis => &[Counting, Comparing],
            Self::Theory => &[Narrative, Discourse],
            Self::Ai => &[Writing, Voicing],
            Self::Transmute => &[Operators],
            Self::Output => &[Publishing, Keeping],
        }
    }
}
