//! Links between the pieces of a map-shaped frame: a cause → effect arrow with a + or − sign
//! (connection circles, feedback loops), or an arrow named by its relation (concept maps:
//! "leads to", "is part of", or the user's own words). Relations reuse the canvas
//! connection types, so a frame and a canvas say the same thing the same way. Keys and
//! field names are persisted: never rename one.

use super::spec::FrameSpec;
use super::tool::ToolKey;
use crate::domain::canvas::LinkKind;
use crate::domain::document::keyed::keyed_enum;
use crate::domain::PostId;
use serde::{Deserialize, Serialize};

keyed_enum! {
    /// How a cause moves its effect: the same way (+) or the opposite way (−).
    Sign {
        Plus => "plus",
        Minus => "minus",
    }
}

impl Sign {
    /// The other sign.
    pub const fn flipped(self) -> Self {
        match self {
            Self::Plus => Self::Minus,
            Self::Minus => Self::Plus,
        }
    }

    /// "+" or "−".
    pub const fn mark(self) -> &'static str {
        match self {
            Self::Plus => "+",
            Self::Minus => "−",
        }
    }
}

/// What a tool's links say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkStyle {
    /// Cause → effect, + or −.
    Signed,
    /// A relation in words.
    Labelled,
}

/// The links `tool` draws between its pieces (`None`: a tool without links).
pub const fn link_style(tool: ToolKey) -> Option<LinkStyle> {
    match tool {
        ToolKey::ConnectionCircles | ToolKey::BalancingLoop | ToolKey::ReinforcingLoop => Some(LinkStyle::Signed),
        ToolKey::ConceptMap => Some(LinkStyle::Labelled),
        _ => None,
    }
}

/// An arrow from one piece to another.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PieceLink {
    /// Unique within its frame.
    pub id: u32,
    pub from: PostId,
    pub to: PostId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign: Option<Sign>,
    /// The relation of a labelled link (the user's own words when `Custom`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<LinkKind>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Why the two are linked, in one line (an agent's reason).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why: String,
}

impl PieceLink {
    /// A new link of `style`'s default: + for a signed one, "leads to" for a labelled one.
    pub fn new(id: u32, from: &PostId, to: &PostId, style: LinkStyle) -> Self {
        let (sign, kind) = match style {
            LinkStyle::Signed => (Some(Sign::Plus), None),
            LinkStyle::Labelled => (None, Some(LinkKind::LeadsTo)),
        };
        Self { id, from: from.clone(), to: to.clone(), sign, kind, label: String::new(), why: String::new() }
    }

    /// Whether `post` is one of its ends.
    pub fn touches(&self, post: &PostId) -> bool {
        &self.from == post || &self.to == post
    }
}

impl FrameSpec {
    /// The link `id`.
    pub fn edge(&self, id: u32) -> Option<&PieceLink> {
        self.edges.iter().find(|edge| edge.id == id)
    }

    fn edge_mut(&mut self, id: u32) -> Option<&mut PieceLink> {
        self.edges.iter_mut().find(|edge| edge.id == id)
    }

    /// Draws a link from `from` to `to` in `style`, returning its id; `None` for a link from a
    /// piece to itself or one already drawn the same way.
    pub fn connect(&mut self, from: &PostId, to: &PostId, style: LinkStyle) -> Option<u32> {
        if from == to || self.edges.iter().any(|edge| &edge.from == from && &edge.to == to) {
            return None;
        }
        let id = self.edges.iter().map(|edge| edge.id + 1).max().unwrap_or(1);
        self.edges.push(PieceLink::new(id, from, to, style));
        Some(id)
    }

    /// Adds `link` as drawn (a kept suggestion), under a new id; `None` as for [`Self::connect`].
    pub fn connect_as(&mut self, mut link: PieceLink) -> Option<u32> {
        let style = if link.sign.is_some() { LinkStyle::Signed } else { LinkStyle::Labelled };
        let id = self.connect(&link.from, &link.to, style)?;
        link.id = id;
        *self.edge_mut(id)? = link;
        Some(id)
    }

    /// Flips the sign of link `id` (a link without one becomes +); whether it was found.
    pub fn flip_sign(&mut self, id: u32) -> bool {
        self.edge_mut(id).map(|edge| edge.sign = Some(edge.sign.map_or(Sign::Plus, Sign::flipped))).is_some()
    }

    /// Names link `id` by `kind`, with `label` as its words (kept only for `Custom`).
    pub fn relabel(&mut self, id: u32, kind: LinkKind, label: &str) -> bool {
        let label = if kind == LinkKind::Custom { label.trim().to_string() } else { String::new() };
        self.edge_mut(id).map(|edge| (edge.kind, edge.label) = (Some(kind), label)).is_some()
    }

    /// Takes link `id` away; whether it was there.
    pub fn disconnect(&mut self, id: u32) -> bool {
        let before = self.edges.len();
        self.edges.retain(|edge| edge.id != id);
        self.edges.len() != before
    }

    /// Takes away every link touching `post` (it left the board).
    pub fn forget_piece(&mut self, post: &PostId) {
        self.edges.retain(|edge| !edge.touches(post));
    }
}
