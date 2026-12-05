//! What a rule's conditions see of a post, and the words its templates fill in.

use super::super::AppState;
use crate::domain::post::PostKind;
use crate::domain::rules::template::{title_of, TemplateWords};
use crate::domain::rules::{plain_tag, KindIs, PostFacts};
use crate::domain::symbols::EntrySymbol;
use crate::domain::Post;

impl AppState {
    /// The facts of `post`, filed in the collections named `collections`.
    pub fn rule_facts(&self, post: &Post, collections: Vec<String>) -> PostFacts {
        let todo = post.extras.symbols.entry == Some(EntrySymbol::Task) || !self.post_todos(&post.id).is_empty();
        let kinds = [(post.kind == PostKind::Question, KindIs::Question), (todo, KindIs::Todo), (post.kind.is_feeling(), KindIs::Feeling)];
        PostFacts {
            author: self.actor_kind(&post.author_id),
            tags: Post::parse_hashtags(&post.content).iter().map(|tag| plain_tag(tag)).collect(),
            text: post.content.to_lowercase(),
            kinds: kinds.into_iter().filter_map(|(is, kind)| is.then_some(kind)).collect(),
            collections,
            state: post.extras.symbols.state,
            garden: post.extras.garden.map(|note| note.maturity),
            written: post.created_at,
            replies: post.replies_count,
        }
    }

    /// The words a template fills in from `post` (none without one).
    pub fn template_words(&self, post: Option<&Post>) -> TemplateWords {
        let date = crate::time::local_now().date().to_string();
        let Some(post) = post else { return TemplateWords { date, ..TemplateWords::default() } };
        TemplateWords {
            title: title_of(&post.content),
            author: self.author_of(post).name.clone(),
            date,
            tag: Post::parse_hashtags(&post.content).first().map(|tag| plain_tag(tag)).unwrap_or_default(),
        }
    }
}
