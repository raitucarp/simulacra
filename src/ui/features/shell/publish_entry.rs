//! The ways into a publication from elsewhere: a post's menu (Share & copy ▸ Add to
//! publication ▸), a collection's menu (Publish ▸), New ▸ Publication… and the palette; and
//! the cover picture a publish carries.

use super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::publish::book::{title_of, Cover};
use crate::domain::PostId;
use crate::ui::features::publish::PostPublishEvent;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

/// Most publications a menu offers to add to.
pub(super) const RECENT_PUBLICATIONS: usize = 6;

/// The cover picture at `path`, when it can be read as an image the writers embed.
pub(super) fn cover_of(path: &str) -> Option<Cover> {
    let path = std::path::Path::new(path);
    let extension = path.extension()?.to_string_lossy().to_lowercase();
    let media_type = match extension.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => return None,
    };
    let bytes = std::fs::read(path).ok()?;
    Some(Cover { name: format!("cover.{extension}"), media_type: media_type.to_string(), bytes })
}

impl AppView {
    /// The active network's latest publications: id and title.
    pub(super) fn recent_publications(&self) -> Vec<(PostId, String)> {
        self.state.network_publications().take(RECENT_PUBLICATIONS).map(|(post, _)| (post.id.clone(), title_of(&post.content))).collect()
    }

    /// Opens the Publications place (the list, or the publication left open).
    pub(super) fn go_publications(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.select_nav(crate::state::NavigationTab::Publications, window, cx);
    }

    pub(super) fn on_post_publish(&mut self, event: PostPublishEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            PostPublishEvent::AddPost { post, publication } => self.add_to_publication_now(&publication, vec![post], window, cx),
            PostPublishEvent::NewWithPost(post) => self.new_publication(vec![post], window, cx),
            PostPublishEvent::AddCollection { collection, publication } => {
                let posts = self.collection_posts(&collection);
                self.add_to_publication_now(&publication, posts, window, cx);
            }
            PostPublishEvent::NewFromCollection(collection) => {
                let posts = self.collection_posts(&collection);
                self.new_publication(posts, window, cx);
                if let Some(name) = self.network_collections().into_iter().find(|(id, _)| *id == collection).map(|(_, name)| name) {
                    self.edit_open(|spec| spec.meta.title = name, window, cx);
                }
            }
        }
        cx.notify();
    }

    fn add_to_publication_now(&mut self, publication: &PostId, posts: Vec<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.add_to_publication(publication, posts) {
            Ok(added) => {
                let title = self.state.publications.get(publication).map(|p| title_of(&p.content)).unwrap_or_default();
                self.toast(ToastKind::Confirmation, Notification::success(t!("publish.added", count = added, title = title).to_string()), window, cx);
            }
            Err(error) => self.toast(ToastKind::Confirmation, Notification::error(error.to_string()), window, cx),
        }
    }
}
