//! What the composers' suggestion popover offers, read from the store each time one opens: the
//! active network's agents for `@`, its tags by use for `#`, its newest posts for `[[`. Also
//! what a `[[post_…]]` reads as while it is typed (the opening words the feed's pill shows).

use super::view::AppView;
use crate::domain::compose::assist::{Candidate, TriggerKind};
use crate::domain::post::readable_line;
use crate::domain::Post;
use crate::state::AppState;
use crate::ui::features::composer::{AssistSource, AssistSources};
use crate::ui::features::post::PostLookup;
use gpui_kit::*;
use rust_i18n::t;
use std::collections::HashMap;
use std::rc::Rc;

/// The newest posts a `[[` search reads.
const LINK_POOL: usize = 400;
/// Characters of a post kept as its row title (the row ellipsizes the rest).
const TITLE_CHARS: usize = 120;

/// The store behind the popover, read through the root view.
struct StoreSource(WeakEntity<AppView>);

impl AssistSource for StoreSource {
    fn candidates(&self, kind: TriggerKind, cx: &App) -> Vec<Candidate> {
        let Some(view) = self.0.upgrade() else { return Vec::new() };
        let state = &view.read(cx).state;
        match kind {
            TriggerKind::Mention => agents(state),
            TriggerKind::Hashtag => tags(state.current_network_posts()),
            TriggerKind::Link => posts(state),
        }
    }

    fn link_label(&self, target: &str, cx: &App) -> Option<String> {
        let view = self.0.upgrade()?;
        let state = &view.read(cx).state;
        state.find_post(target.trim())?;
        Some(state.resolve_wikilink(target))
    }
}

impl AppView {
    /// Points the composers' suggestion popover at this view's store.
    pub(super) fn install_compose_sources(cx: &mut Context<Self>) {
        let source = StoreSource(cx.weak_entity());
        cx.set_global(AssistSources(Rc::new(source)));
    }
}

/// The active network's agents, as `@handle` rows with their faces.
fn agents(state: &AppState) -> Vec<Candidate> {
    state
        .current_network_agents()
        .into_iter()
        .map(|agent| {
            let handle = agent.display_handle();
            let detail = crate::ui::atoms::ai_label(&agent.role).map_or_else(|| handle.clone(), |label| format!("{handle}{}{label}", crate::i18n::COUNT_SEPARATOR)); // U-16: named as AI
            Candidate { kind: TriggerKind::Mention, insert: handle.clone(), title: agent.name.clone(), detail, keys: vec![agent.handle.clone(), agent.name.clone()], avatar: Some(agent.clone()) }
        })
        .collect()
}

/// The tags `posts` use, most used first (ties alphabetically), each as written most recently.
pub(super) fn tags<'a>(posts: impl Iterator<Item = &'a Post>) -> Vec<Candidate> {
    let mut seen: HashMap<String, (String, usize)> = HashMap::new();
    for post in posts.filter(|post| !post.is_locked()) {
        for tag in Post::parse_hashtags(&post.content) {
            seen.entry(tag.to_lowercase()).or_insert_with(|| (tag.clone(), 0)).1 += 1;
        }
    }
    let mut counted: Vec<(String, usize)> = seen.into_values().collect();
    counted.sort_by(|(a, a_uses), (b, b_uses)| b_uses.cmp(a_uses).then_with(|| a.to_lowercase().cmp(&b.to_lowercase())));
    counted
        .into_iter()
        .map(|(tag, uses)| {
            let detail = if uses == 1 { t!("composer.assist.tag_one").to_string() } else { t!("composer.assist.tag_many", count = uses).to_string() };
            Candidate { kind: TriggerKind::Hashtag, insert: tag.clone(), title: tag, detail, keys: Vec::new(), avatar: None }
        })
        .collect()
}

/// The newest posts of the feed, as rows with their opening words, author and age.
fn posts(state: &AppState) -> Vec<Candidate> {
    state
        .feed_posts()
        .filter(|post| !post.is_locked())
        .take(LINK_POOL)
        .map(|post| {
            let author = state.author_of(post);
            let line = readable_line(&post.content);
            let title = if line.trim().is_empty() { t!("composer.assist.no_text").to_string() } else { line.chars().take(TITLE_CHARS).collect() };
            let detail = format!("{} · {}", author.name, crate::ui::format::post_stamp(post.created_at));
            Candidate { kind: TriggerKind::Link, insert: format!("[[{}]]", post.id.as_str()), title, detail, keys: vec![line, author.name.clone()], avatar: Some(author.clone()) }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::tags;
    use crate::domain::{Post, Profile};
    use rust_i18n::t;

    fn post(content: &str) -> Post {
        Post::create("post_x", "net", Profile::new_primary("u", "User", "@user"), content).unwrap()
    }

    #[test]
    fn tags_come_most_used_first_whatever_their_case_and_ties_alphabetically() {
        let posts = [post("#Rust and #go"), post("#rust again"), post("#Go #art")];
        let rows = tags(posts.iter());
        let order: Vec<_> = rows.iter().map(|row| (row.insert.as_str(), row.detail.clone())).collect();
        assert_eq!(order[0], ("#go", t!("composer.assist.tag_many", count = 2).to_string()));
        assert_eq!(order[1].0, "#Rust");
        assert_eq!(order[2], ("#art", t!("composer.assist.tag_one").to_string()));
    }
}
