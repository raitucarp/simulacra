//! A connection between two cards: what it means (its type), which way it points, how it is
//! drawn, where it meets each card and how it bends. A connection may carry a "why" post
//! that explains it. Keys and field names are persisted: never rename one.

use super::geometry::Side;
use crate::domain::document::keyed::keyed_enum;
use crate::domain::post::Tint;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// What a connection says about its two ends.
    #[derive(Default)]
    LinkKind {
        #[default]
        Supports => "supports",
        Contradicts => "contradicts",
        Causes => "causes",
        LeadsTo => "leads_to",
        ExampleOf => "example_of",
        PartOf => "part_of",
        QuestionFor => "question_for",
        Answers => "answers",
        /// Named by the user (the connection's label).
        Custom => "custom",
    }
}

keyed_enum! {
    /// Which way a connection points.
    #[derive(Default)]
    Direction {
        None => "none",
        #[default]
        Forward => "forward",
        Both => "both",
    }
}

keyed_enum! {
    /// The stroke pattern.
    #[derive(Default)]
    Dash {
        #[default]
        Solid => "solid",
        Dashed => "dashed",
        Dotted => "dotted",
    }
}

keyed_enum! {
    /// The stroke thickness.
    #[derive(Default)]
    Weight {
        Thin => "thin",
        #[default]
        Regular => "regular",
        Bold => "bold",
    }
}

keyed_enum! {
    /// How the line bends between its ends.
    #[derive(Default)]
    Routing {
        #[default]
        Curved => "curved",
        Straight => "straight",
        Elbow => "elbow",
    }
}

/// How a connection is drawn: pattern, thickness and colour (a theme tint).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LineStyle {
    pub dash: Dash,
    pub weight: Weight,
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "crate::domain::post::lenient_tint")]
    pub tint: Option<Tint>,
}

impl LinkKind {
    /// The look a new connection of this type starts with: contradictions dashed in rose,
    /// questions dotted in sky, causes bold, and so on.
    pub const fn default_style(self) -> LineStyle {
        let (dash, weight, tint) = match self {
            Self::Supports => (Dash::Solid, Weight::Regular, Some(Tint::Mint)),
            Self::Contradicts => (Dash::Dashed, Weight::Regular, Some(Tint::Rose)),
            Self::Causes => (Dash::Solid, Weight::Bold, Some(Tint::Amber)),
            Self::LeadsTo => (Dash::Solid, Weight::Regular, None),
            Self::ExampleOf => (Dash::Dotted, Weight::Regular, Some(Tint::Violet)),
            Self::PartOf => (Dash::Solid, Weight::Thin, Some(Tint::Slate)),
            Self::QuestionFor => (Dash::Dotted, Weight::Regular, Some(Tint::Sky)),
            Self::Answers => (Dash::Solid, Weight::Regular, Some(Tint::Sky)),
            Self::Custom => (Dash::Solid, Weight::Regular, None),
        };
        LineStyle { dash, weight, tint }
    }

    /// Which way a new connection of this type points (`part of` and `supports` read from
    /// the part to the whole; nothing is two-way by default).
    pub const fn default_direction(self) -> Direction {
        Direction::Forward
    }
}

/// One end of a connection: the card's post and the side it meets.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LinkEnd {
    pub post: PostId,
    #[serde(default, skip_serializing_if = "is_auto")]
    pub side: Side,
}

fn is_auto(side: &Side) -> bool {
    *side == Side::Auto
}

impl LinkEnd {
    pub fn of(post: &PostId) -> Self {
        Self { post: post.clone(), side: Side::Auto }
    }
}

/// A connection between two cards on one canvas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Connection {
    /// Unique within its canvas.
    pub id: u32,
    pub from: LinkEnd,
    pub to: LinkEnd,
    #[serde(default)]
    pub kind: LinkKind,
    #[serde(default)]
    pub direction: Direction,
    #[serde(default)]
    pub style: LineStyle,
    /// Shown on the line; the name of a custom connection.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(default)]
    pub routing: Routing,
    /// A post explaining why the two are connected, opened by clicking the line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<PostId>,
}

impl Connection {
    /// A new connection of `kind` from `from` to `to`, in that type's default look.
    pub fn new(id: u32, from: &PostId, to: &PostId, kind: LinkKind) -> Self {
        Self { id, from: LinkEnd::of(from), to: LinkEnd::of(to), kind, direction: kind.default_direction(), style: kind.default_style(), label: String::new(), routing: Routing::default(), why: None }
    }

    /// Whether `post` is one of its ends.
    pub fn touches(&self, post: &PostId) -> bool {
        &self.from.post == post || &self.to.post == post
    }

    /// The two ends as an unordered pair (for duplicate checks of two-way or undirected links).
    pub fn pair(&self) -> (&PostId, &PostId) {
        if self.from.post <= self.to.post { (&self.from.post, &self.to.post) } else { (&self.to.post, &self.from.post) }
    }

    /// Changes the type, taking on its default look unless the user restyled it.
    pub fn retyped(mut self, kind: LinkKind) -> Self {
        if self.style == self.kind.default_style() {
            self.style = kind.default_style();
        }
        self.kind = kind;
        self
    }
}
