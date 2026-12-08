//! Post properties on the research canvas: each property of a placed post whose value is
//! another placed post ("Source: <post>") becomes a labelled, dotted, read-only connection.
//! The label is the key as the reader sees it (a starter key in their language).

use crate::domain::canvas::PropertyLink;
use crate::domain::post::properties::PropertyEdge;

/// The connections drawn for `edges`, each labelled by `label` of its key.
pub(super) fn property_links(edges: Vec<PropertyEdge>, label: impl Fn(&str) -> String) -> Vec<PropertyLink> {
    edges.into_iter().map(|edge| PropertyLink { label: label(&edge.key), from: edge.from, to: edge.to }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::PostId;

    fn edge(from: &str, key: &str, to: &str) -> PropertyEdge {
        PropertyEdge { from: PostId::new(from), key: key.to_string(), to: PostId::new(to) }
    }

    #[test]
    fn each_edge_becomes_a_link_labelled_by_its_key() {
        let edges = vec![edge("a", "source", "b"), edge("b", "mentor", "c")];
        let links = property_links(edges, |key| key.to_uppercase());
        assert_eq!(links.len(), 2);
        assert_eq!((links[0].from.as_str(), links[0].to.as_str(), links[0].label.as_str()), ("a", "b", "SOURCE"));
        assert_eq!((links[1].from.as_str(), links[1].to.as_str(), links[1].label.as_str()), ("b", "c", "MENTOR"));
    }

    #[test]
    fn starter_keys_read_in_the_reader_s_words_and_others_as_typed() {
        let links = property_links(vec![edge("a", "inspired by", "b"), edge("a", "mentor", "b")], crate::ui::features::properties::keys::key_label);
        assert_eq!(links[0].label, rust_i18n::t!("properties.key.inspired_by").to_string());
        assert_eq!(links[1].label, "mentor");
        assert!(property_links(Vec::new(), |key| key.to_string()).is_empty());
    }
}
