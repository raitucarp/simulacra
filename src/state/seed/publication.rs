//! The demo publication: the first network's posts arranged as a short book, so the
//! Publications place has something to show on first run.

use crate::domain::post::PostKind;
use crate::domain::publish::{ChainEntry, EntryRole, PublicationSpec, TemplateKey};
use crate::domain::{NetworkId, Post, PostId, ProfileId};

/// Its post id.
pub const SEED_PUBLICATION_ID: &str = "post_seed_publication";
/// The user's own persona, who arranged it.
const AUTHOR: &str = "user_main";
/// The most posts it arranges.
const MOST: usize = 5;

/// The chain: each pick's role and depth, an interlude before the last pick and a separator
/// at the end.
fn arranged(picks: &[&Post]) -> PublicationSpec {
    let mut spec = PublicationSpec::titled("Notes from the network", "en");
    spec.meta.subtitle = "A first collection".to_string();
    spec.meta.author = "Simulacra".to_string();
    spec.template = TemplateKey::Book;
    let roles = [(EntryRole::Epigraph, 0), (EntryRole::Part, 0), (EntryRole::Chapter, 1), (EntryRole::Chapter, 1), (EntryRole::Chapter, 0)];
    for (n, (post, (role, depth))) in picks.iter().zip(roles).enumerate() {
        if n + 1 == picks.len() {
            spec.add_interlude(None, "A pause between two ideas.");
        }
        spec.entries.push(ChainEntry { depth, role, ..ChainEntry::post(post.id.clone()) });
    }
    spec.add_separator(None);
    spec
}

/// The demo publication over the posts of `network` in `posts`, oldest first (`None` when the
/// network has fewer than two posts).
pub fn seed_publication(posts: &[Post], network: &NetworkId) -> Option<Post> {
    let mut picks: Vec<&Post> = posts.iter().filter(|p| &p.network_id == network && p.repost_id.is_none()).collect();
    picks.sort_by_key(|post| post.created_at);
    picks.truncate(MOST);
    if picks.len() < 2 {
        return None;
    }
    let spec = arranged(&picks);
    let mut post = Post::create_with_attachments(PostId::new(SEED_PUBLICATION_ID), network.clone(), ProfileId::new(AUTHOR), &format!("{}\n{}", spec.meta.title, spec.meta.subtitle), None, None, None, None, None).ok()?;
    post.created_at = picks[picks.len() - 1].created_at;
    post.kind = PostKind::Publication(Box::new(spec));
    Some(post)
}
