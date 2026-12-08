//! Connections that come from elsewhere and are drawn on a canvas without being stored in
//! it. Post properties whose values are other posts ("Author: <post>") arrive here as
//! [`PropertyLink`]s and show as labelled, dotted connections between cards that are both on
//! the canvas. Ids count down from `u32::MAX`, so they never meet stored ids.

use super::link::{Connection, Dash, LinkKind, Weight};
use super::spec::CanvasSpec;
use crate::domain::PostId;

/// "`from` has property `label` whose value is `to`."
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyLink {
    pub from: PostId,
    pub to: PostId,
    pub label: String,
}

/// Whether connection `id` was derived (not stored, so not editable).
pub const fn is_derived(id: u32) -> bool {
    id > u32::MAX / 2
}

/// The drawable connections for `properties` on `spec`: both ends on the canvas, and not
/// already drawn by hand with the same label.
pub fn derived_links(spec: &CanvasSpec, properties: &[PropertyLink]) -> Vec<Connection> {
    properties
        .iter()
        .filter(|p| p.from != p.to && spec.holds(&p.from) && spec.holds(&p.to))
        .filter(|p| !spec.links.iter().any(|l| l.from.post == p.from && l.to.post == p.to && l.label == p.label))
        .enumerate()
        .map(|(i, p)| {
            let mut link = Connection::new(u32::MAX - i as u32, &p.from, &p.to, LinkKind::Custom);
            link.label = p.label.clone();
            link.style.dash = Dash::Dotted;
            link.style.weight = Weight::Thin;
            link
        })
        .collect()
}
