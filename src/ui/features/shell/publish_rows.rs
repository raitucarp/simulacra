//! What the Publications place lists: the publication cards, the chain's rows, the Shelf's
//! choices and posts, and the releases.

use super::view::AppView;
use crate::domain::data::saved::ItemRef;
use crate::domain::document::CollectionId;
use crate::domain::publish::book::title_of;
use crate::domain::publish::{EntryItem, PublicationSpec};
use crate::domain::{Post, PostId};
use crate::ui::features::data::format_time;
use crate::ui::features::publish::{ChainRow, PubCard, ReleaseRow, RowKind, ShelfRow, ShelfSource};

/// Most posts the Shelf lists, and most tags and threads it offers.
const SHELF_LIMIT: usize = 80;
const CHOICE_LIMIT: usize = 24;

impl AppView {
    pub(super) fn publication_cards(&self) -> Vec<PubCard> {
        self.state.network_publications().map(|(post, spec)| PubCard {
            id: post.id.clone(),
            title: title_of(&post.content),
            subtitle: spec.meta.subtitle.clone(),
            template: spec.template,
            entries: spec.post_ids().len(),
            released: spec.last_release().map(|r| (r.version, format_time(r.at))),
        }).collect()
    }

    pub(super) fn chain_rows(&self, spec: &PublicationSpec) -> Vec<ChainRow> {
        let numbers = spec.numbers();
        spec.entries.iter().zip(numbers).enumerate().map(|(index, (entry, number))| {
            let (kind, title, pinned, post) = match &entry.item {
                EntryItem::Post { id, version } => (RowKind::Post, self.state.get_post(id).map(|p| title_of(&p.content)).unwrap_or_default(), *version, self.state.get_post(id)),
                EntryItem::Separator => (RowKind::Separator, String::new(), None, None),
                EntryItem::Note { text } => (RowKind::Note, title_of(text), None, None),
            };
            let missing = kind == RowKind::Post && post.is_none_or(Post::is_locked);
            let versions = post.map(|p| self.state.kept_versions(&p.id)).unwrap_or_default();
            ChainRow { index, depth: entry.depth, role: entry.role, kind, title, number, pinned, versions, missing }
        }).collect()
    }

    /// A collection's posts, in its order.
    pub(super) fn collection_posts(&self, collection: &CollectionId) -> Vec<PostId> {
        let mut entries: Vec<_> = self.data.shelf.entries_of(collection).filter_map(|e| match &e.item {
            ItemRef::Post(id) if self.state.get_post(id).is_some() => Some((e.position, id.clone())),
            _ => None,
        }).collect();
        entries.sort_by_key(|(position, _)| *position);
        entries.into_iter().map(|(_, id)| id).collect()
    }

    fn tags(&self) -> Vec<(String, String)> {
        let mut counts: Vec<(String, usize)> = Vec::new();
        for tag in self.state.current_network_posts().flat_map(|post| Post::parse_hashtags(&post.content)) {
            let tag = tag.trim_start_matches('#').to_lowercase();
            match counts.iter_mut().find(|(seen, _)| *seen == tag) {
                Some((_, n)) => *n += 1,
                None => counts.push((tag, 1)),
            }
        }
        counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        counts.into_iter().take(CHOICE_LIMIT).map(|(tag, n)| (tag.clone(), format!("#{tag} ({n})"))).collect()
    }

    pub(super) fn shelf_choices(&self) -> Vec<(String, String)> {
        match self.publish.source {
            ShelfSource::Collection => self.network_collections().into_iter().map(|(id, name)| (id.as_str().to_string(), name)).collect(),
            ShelfSource::Tag => self.tags(),
            ShelfSource::Thread => self.state.current_network_posts().filter(|p| p.reply_to_id.is_none() && p.replies_count > 0 && !p.is_locked()).take(CHOICE_LIMIT).map(|p| (p.id.as_str().to_string(), title_of(&p.content))).collect(),
            ShelfSource::Search => Vec::new(),
        }
    }

    fn shelf_posts(&self, query: &str) -> Vec<&Post> {
        let picked = self.publish.picked.as_deref().unwrap_or_default();
        let open = |p: &&Post| !p.is_locked() && (p.kind.is_standard() || p.kind.is_feeling() || p.kind == crate::domain::post::PostKind::Question);
        match self.publish.source {
            ShelfSource::Collection => self.collection_posts(&CollectionId::new(picked)).iter().filter_map(|id| self.state.get_post(id)).collect(),
            ShelfSource::Tag if !picked.is_empty() => self.state.current_network_posts().filter(open).filter(|p| Post::parse_hashtags(&p.content).iter().any(|t| t.trim_start_matches('#').eq_ignore_ascii_case(picked))).collect(),
            ShelfSource::Thread if !picked.is_empty() => self.state.thread_of(&PostId::new(picked)),
            ShelfSource::Search => {
                let words = query.trim().to_lowercase();
                self.state.current_network_posts().filter(open).filter(|p| words.is_empty() || p.content.to_lowercase().contains(&words)).collect()
            }
            _ => Vec::new(),
        }
    }

    pub(super) fn shelf_rows(&self, spec: &PublicationSpec, query: &str) -> Vec<ShelfRow> {
        self.shelf_posts(query).into_iter().take(SHELF_LIMIT).map(|post| ShelfRow {
            id: post.id.clone(),
            title: title_of(&post.content),
            meta: format!("{} · {}", self.state.author_of(post).name, format_time(post.created_at)),
            added: spec.contains(&post.id),
        }).collect()
    }

    pub(super) fn release_rows(&self, spec: &PublicationSpec) -> Vec<ReleaseRow> {
        spec.releases.iter().enumerate().map(|(index, r)| ReleaseRow { index, version: r.version, when: format_time(r.at), format: r.format, target: r.target, place: r.place.clone() }).collect()
    }
}
