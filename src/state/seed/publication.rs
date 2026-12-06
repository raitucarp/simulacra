//! The demo publication: a few root posts of the first network arranged as a short book, so
//! the Publications place has something to show on first run.

use crate::domain::post::PostKind;
use crate::domain::publish::{ChainEntry, EntryRole, PublicationSpec, TemplateKey};
use crate::domain::{Post, PostId, ProfileId};

/// Its post id.
pub const SEED_PUBLICATION_ID: &str = "post_seed_publication";
/// The user's own persona, who arranged it.
const AUTHOR: &str = "user_main";

/// The chain: each pick's role and depth, a separator and an interlude between them.
fn arranged(picks: &[&Post]) -> PublicationSpec {
    let mut spec = PublicationSpec::titled("Notes from the network", "en");
    spec.meta.subtitle = "A first collection".to_string();
    spec.meta.author = "Simulacra".to_string();
    spec.template = TemplateKey::Book;
    let roles = [(EntryRole::Epigraph, 0), (EntryRole::Part, 0), (EntryRole::Chapter, 1), (EntryRole::Chapter, 1), (EntryRole::Chapter, 0)];
    for (n, (post, (role, depth))) in picks.iter().zip(roles).enumerate() {
        if n == 3 {
            spec.add_interlude(None, "A pause between two ideas.");
        }
        spec.entries.push(ChainEntry { depth, role, ..ChainEntry::post(post.id.clone()) });
    }
    spec.add_separator(None);
    spec
}

/// The demo publication over `posts` (`None` when the first network has too few root posts).
pub fn seed_publication(posts: &[Post]) -> Option<Post> {
    let network = posts.first()?.network_id.clone();
    let picks: Vec<&Post> = posts.iter().filter(|p| p.network_id == network && p.reply_to_id.is_none() && p.repost_id.is_none()).take(5).collect();
    if picks.len() < 5 {
        return None;
    }
    let spec = arranged(&picks);
    let mut post = Post::create_with_attachments(PostId::new(SEED_PUBLICATION_ID), network, ProfileId::new(AUTHOR), &format!("{}\n{}", spec.meta.title, spec.meta.subtitle), None, None, None, None, None).ok()?;
    post.created_at = picks[picks.len() - 1].created_at;
    post.kind = PostKind::Publication(Box::new(spec));
    Some(post)
}
