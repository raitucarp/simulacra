//! The Publications place in the shell: what it keeps for the session (the open publication,
//! the Shelf's source and pick, the preview tab, the sheets and their fields) and the view it
//! shows.

use super::binder::Binder;
use super::view::AppView;
use crate::domain::data::history::SemVer;
use crate::domain::PostId;
use crate::ui::features::publish::{render_publish_page, ArrangeView, MetaInputs, PreviewTab, PublishView, ShelfSource, ShelfView};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use jiff::Timestamp;
use rust_i18n::t;
use std::rc::Rc;

/// The fields of the open publication's screen.
pub struct ArrangeFields {
    pub query: Entity<InputState>,
    pub interlude: Entity<InputState>,
}

/// What the Publications place keeps for the session.
#[derive(Default)]
pub struct PublishHost {
    pub open: Option<PostId>,
    pub source: ShelfSource,
    pub picked: Option<String>,
    pub tab: PreviewTab,
    pub templates_open: bool,
    pub meta: Option<MetaInputs>,
    pub fields: Option<ArrangeFields>,
    /// The Shelf's search words, as typed.
    pub query: String,
}

impl AppView {
    /// Opens publication `id` on its Arrange screen (its fields made the first time).
    pub(super) fn open_publication(&mut self, id: PostId, window: &mut Window, cx: &mut Context<Self>) {
        if self.publish.fields.is_none() {
            let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("publish.shelf.search_placeholder").to_string()));
            let interlude = cx.new(|cx| InputState::new(window, cx).placeholder(t!("publish.chain.interlude_placeholder").to_string()));
            let notify = |this: &mut AppView, input: &Entity<InputState>, event: &InputEvent, _: &mut Window, cx: &mut Context<AppView>| {
                if matches!(event, InputEvent::Change) {
                    this.publish.query = input.read(cx).value().to_string();
                    cx.notify();
                }
            };
            cx.subscribe_in(&query, window, notify).detach();
            self.publish.fields = Some(ArrangeFields { query, interlude });
        }
        self.publish.open = Some(id);
        self.publish.meta = None;
        self.publish.templates_open = false;
        if self.state.active_tab != crate::state::NavigationTab::Publications {
            self.select_nav(crate::state::NavigationTab::Publications, window, cx);
        }
    }

    fn arrange_view(&self, id: &PostId) -> Option<ArrangeView<'_>> {
        let (post, spec) = (self.state.publications.get(id)?, self.state.publications.spec(id)?);
        let fields = self.publish.fields.as_ref()?;
        let shelf = ShelfView { source: self.publish.source, choices: self.shelf_choices(), picked: self.publish.picked.clone(), rows: self.shelf_rows(spec, &self.publish.query), query: fields.query.clone() };
        let posts = spec.snapshot(&|post| self.state.shown_version(post));
        let next = spec.next_version(&posts);
        let book = self.state.publication_book(id, next, Timestamp::now())?;
        Some(ArrangeView {
            id: id.clone(),
            title: crate::domain::publish::book::title_of(&post.content),
            template: spec.template,
            rows: self.chain_rows(spec),
            shelf,
            book,
            tab: self.publish.tab,
            releases: self.release_rows(spec),
            changes: self.changes_words(spec, &posts, next),
            templates_open: self.publish.templates_open,
            meta: self.publish.meta.as_ref(),
            interlude: fields.interlude.clone(),
        })
    }

    /// What changed since the last release, and the version the next publish takes.
    fn changes_words(&self, spec: &crate::domain::publish::PublicationSpec, posts: &[(PostId, SemVer)], next: SemVer) -> Option<String> {
        let last = spec.last_release()?;
        let diff = spec.since_last(posts);
        if diff.is_empty() {
            return Some(t!("publish.changes.none", version = last.version.to_string()).to_string());
        }
        Some(t!("publish.changes.some", added = diff.added.len(), removed = diff.removed.len(), changed = diff.changed.len(), version = last.version.to_string(), next = next.to_string()).to_string())
    }

    /// The Publications place as it stands.
    pub(super) fn publish_page(&self, bind: &Binder) -> AnyElement {
        let arrange = self.publish.open.as_ref().and_then(|id| self.arrange_view(id));
        let view = PublishView { list: self.publication_cards(), arrange, on_event: Rc::new(bind.with(Self::on_publish_event)) };
        render_publish_page(view, &self.theme)
    }
}
