//! Writing a graph's outputs: each as the user's posts, then filed into the collection or
//! added to the publication its output names, with a notice of what was written and added.

use super::super::view::AppView;
use crate::domain::alchemy::{OutputAction, Writing};
use crate::domain::document::CollectionId;
use crate::domain::rules::title_of;
use crate::domain::PostId;
use crate::error::Result;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// Writes every output of graph `graph` as posts, then tells the bench how many.
    pub(in crate::ui::features::shell) fn write_alchemy_outputs(&mut self, graph: &PostId, writings: &[Writing], window: &mut Window, cx: &mut Context<Self>) {
        let mut count = 0;
        for writing in writings {
            let placed = self.state.write_alchemy(graph, writing).and_then(|ids| {
                count += ids.len();
                self.place_alchemy_posts(writing, &ids, window, cx)
            });
            if let Err(err) = placed {
                self.report_storage_failure(&err, window, cx);
                break;
            }
        }
        if let Some(host) = &self.alchemy {
            host.panel.update(cx, |panel, cx| panel.wrote(count, cx));
        }
        self.notify_data(t!("alchemy.notice.wrote", count = count).to_string(), window, cx);
    }

    /// Files the posts `ids` written for `writing` in its collection, or adds them to its
    /// publication (saying how many were added there).
    fn place_alchemy_posts(&mut self, writing: &Writing, ids: &[PostId], window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        if let OutputAction::Collection(collection) = &writing.action {
            for id in ids {
                self.file_post(id, &CollectionId::new(collection.clone()), window, cx);
            }
        }
        if let Some((publication, added)) = self.state.publish_alchemy(writing, ids)? {
            let title = self.state.publications.get(&publication).map(|post| title_of(&post.content)).unwrap_or_default();
            self.notify_data(t!("publish.added", count = added, title = title).to_string(), window, cx);
        }
        Ok(())
    }
}
