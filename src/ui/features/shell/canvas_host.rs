//! The research canvas in the shell: the screen (made the first time it opens), which canvas
//! is open, and the screen's data (the board, what each card shows, the shelf) rebuilt
//! whenever the posts, the open canvas, the open thread or the collections change.

use super::view::AppView;
use crate::domain::data::saved::ItemRef;
use crate::domain::post::{readable_line, PostKind};
use crate::domain::{NetworkId, Post, PostId};
use crate::ui::features::canvas::{CanvasData, CanvasEvent, CanvasPanel, CardInfo, FrameNode, OpenCanvas, ShelfData, ShelfRow};
use crate::ui::features::properties::keys::key_label;
use gpui_kit::*;
use std::collections::HashMap;
use std::rc::Rc;

/// Posts on the shelf's Recent tab.
const RECENT: usize = 30;

/// What the data was last built from: post revision (bumped by property edits too), network,
/// open canvas, open thread, collection entries, language (property labels are translated).
type Stamp = (u64, NetworkId, Option<PostId>, Option<PostId>, usize, String);

/// The canvas screen and which canvas it shows.
pub struct CanvasHost {
    pub panel: Entity<CanvasPanel>,
    /// The canvas on screen (`None`: the starter boards).
    pub open: Option<PostId>,
    stamp: Option<Stamp>,
    _subscription: Subscription,
}

/// Locale key of the badge of a post that is not an ordinary thought.
pub(super) fn badge(kind: &PostKind) -> Option<&'static str> {
    Some(match kind {
        PostKind::Standard => return None,
        PostKind::Feeling { .. } => "canvas.badge.feeling",
        PostKind::Question => "canvas.badge.question",
        PostKind::Rule(_) => "canvas.badge.rule",
        PostKind::Canvas(_) => "canvas.badge.canvas",
        PostKind::Frame(_) => "canvas.badge.frame",
        PostKind::Publication(_) => "canvas.badge.publication",
        PostKind::Alchemy(_) => "canvas.badge.alchemy",
    })
}

impl AppView {
    /// Makes the screen on its first opening, showing the newest canvas.
    pub(super) fn open_canvas_page(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.canvas.is_none() {
            let theme = self.theme.clone();
            let panel = cx.new(|cx| CanvasPanel::new(theme, window, cx));
            let subscription = cx.subscribe_in(&panel, window, |this, _, event: &CanvasEvent, window, cx| this.on_canvas_event(event.clone(), window, cx));
            let open = self.state.canvases().first().map(|post| post.id.clone());
            self.canvas = Some(CanvasHost { panel, open, stamp: None, _subscription: subscription });
        }
        if let Some(host) = &self.canvas {
            let focus = host.panel.read(cx).focus_handle();
            window.focus(&focus, cx);
        }
    }

    /// The screen, when made.
    pub(super) fn canvas_page(&self) -> AnyElement {
        self.canvas.as_ref().map_or_else(|| div().into_any_element(), |host| host.panel.clone().into_any_element())
    }

    /// Render hook: the theme, and fresh data when anything shown changed.
    pub(super) fn sync_canvas(&mut self, cx: &mut Context<Self>) {
        let Some(host) = self.canvas.as_mut() else { return };
        let theme = self.theme.clone();
        host.panel.update(cx, |panel, cx| panel.set_theme(&theme, cx));
        let thread = self.feed.selected_thread_post_id.clone();
        let stamp = (self.state.index.revision(), self.state.active_network_id.clone(), host.open.clone(), thread, self.data.shelf.entries.len(), rust_i18n::locale().to_string());
        if host.stamp.as_ref() == Some(&stamp) {
            return;
        }
        host.stamp = Some(stamp);
        let data = self.canvas_data();
        if let Some(host) = &self.canvas {
            host.panel.update(cx, |panel, cx| panel.set_data(data, cx));
        }
    }

    /// Marks the data stale so it is rebuilt on the next frame.
    pub(super) fn canvas_changed(&mut self, cx: &mut Context<Self>) {
        if let Some(host) = self.canvas.as_mut() {
            host.stamp = None;
        }
        cx.notify();
    }

    fn shelf_row(&self, post: &Post) -> ShelfRow {
        ShelfRow { post: post.id.clone(), text: readable_line(&post.content).into(), author: self.state.author_of(post).name.clone().into() }
    }

    fn card(&self, post: &Post) -> CardInfo {
        let line = readable_line(&post.content);
        let body = post.content.trim().strip_prefix(line.trim()).unwrap_or_default().trim().to_string();
        let author = self.state.author_of(post).clone();
        CardInfo { title: line.into(), body: body.into(), author_name: author.name.clone().into(), author: Some(author), badge: badge(&post.kind), frame: self.frame_node(post) }
    }

    /// What a frame post's card previews of its board.
    fn frame_node(&self, post: &Post) -> Option<FrameNode> {
        post.kind.frame().map(|spec| FrameNode { tool: spec.tool, pieces: self.state.frame_pieces(&post.id).len() })
    }

    fn canvas_shelf(&self) -> ShelfData {
        let posts: Vec<&Post> = self.state.current_network_posts().filter(|post| post.kind.canvas().is_none()).collect();
        let recent = posts.iter().take(RECENT).map(|post| self.shelf_row(post)).collect();
        let everything = Rc::new(posts.iter().map(|post| self.shelf_row(post)).collect());
        let rows_of = |ids: Vec<PostId>| ids.iter().filter_map(|id| self.state.get_post(id)).map(|post| self.shelf_row(post)).collect::<Vec<_>>();
        let collections = self.state.library.collections_of(&self.state.active_network_id).into_iter().map(|collection| {
            let ids = self.data.shelf.entries.iter().filter(|e| e.collection == collection.id).filter_map(|e| match &e.item { ItemRef::Post(id) => Some(id.clone()), ItemRef::Document(_) => None }).collect();
            (collection.name.clone().into(), rows_of(ids))
        }).filter(|(_, rows): &(SharedString, Vec<ShelfRow>)| !rows.is_empty()).collect();
        let thread = self.feed.selected_thread_post_id.clone().map(|id| {
            let mut ids = vec![id.clone()];
            ids.extend(self.state.replies_and_quotes(&id));
            rows_of(ids)
        });
        ShelfData { recent, everything, collections, thread: thread.unwrap_or_default() }
    }

    /// Everything the screen shows.
    fn canvas_data(&self) -> CanvasData {
        let open = self.canvas.as_ref().and_then(|host| host.open.as_ref()).and_then(|id| self.state.get_post(id)).and_then(|post| {
            post.kind.canvas().map(|spec| OpenCanvas { id: post.id.clone(), name: readable_line(&post.content).into(), spec: spec.clone() })
        });
        let ids: Vec<PostId> = open.iter().flat_map(|canvas| canvas.spec.posts()).cloned().collect(); // board order keeps derived ids steady
        let cards: HashMap<PostId, CardInfo> = ids.iter().filter_map(|id| self.state.get_post(id)).map(|post| (post.id.clone(), self.card(post))).collect();
        let canvases = self.state.canvases().into_iter().map(|post| (post.id.clone(), readable_line(&post.content).into())).collect();
        let properties = super::canvas_props::property_links(self.state.property_edges_among(&ids), key_label);
        CanvasData { canvas: open, cards, canvases, shelf: self.canvas_shelf(), properties }
    }
}
