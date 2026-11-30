//! The demo's posts: written, replied to, quoted, captured and scheduled over four months.

use super::records::Sheet;
use crate::domain::post::{PostExtras, PostLifecycle};
use crate::domain::{Post, PostId};
use crate::error::Result;
use crate::state::AppState;
use jiff::Timestamp;
use serde::Deserialize;
use std::collections::HashMap;

const POSTS: &str = include_str!("../../../assets/fixtures/demo_posts.json");

/// One post as the fixture writes it.
#[derive(Deserialize)]
pub(super) struct PostRow {
    pub id: String,
    pub net: String,
    pub author: String,
    pub at: Timestamp,
    #[serde(default)]
    pub likes: usize,
    #[serde(default)]
    pub reply: Option<String>,
    #[serde(default)]
    pub quote: Option<String>,
    pub text: String,
    #[serde(default)]
    pub extras: PostExtras,
    #[serde(default)]
    pub lifecycle: PostLifecycle,
}

impl PostRow {
    fn into_post(self) -> Result<Post> {
        let (reply, quote) = (self.reply.map(PostId::new), self.quote.map(PostId::new));
        let post = Post::create_with_attachments(self.id, self.net, self.author, &self.text, None, None, reply, quote, None)?;
        Ok(Post { created_at: self.at, likes: self.likes, extras: self.extras, lifecycle: self.lifecycle, ..post })
    }
}

/// Publishes the demo's posts.
pub(super) fn add(state: &mut AppState, now: Timestamp) -> Result<()> {
    publish(state, Sheet::read(POSTS, now)?.rows("posts")?)
}

/// Publishes `rows` oldest first, with their reply counters.
pub(super) fn publish(state: &mut AppState, mut rows: Vec<PostRow>) -> Result<()> {
    rows.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
    let mut replies: HashMap<String, usize> = HashMap::new();
    rows.iter().filter_map(|row| row.reply.clone()).for_each(|parent| *replies.entry(parent).or_default() += 1);
    let posts = rows.into_iter().map(|row| {
        let count = replies.get(&row.id).copied().unwrap_or_default();
        Ok(Post { replies_count: count, ..row.into_post()? })
    });
    state.publish_batch(posts.collect::<Result<_>>()?).map(|_| ())
}
