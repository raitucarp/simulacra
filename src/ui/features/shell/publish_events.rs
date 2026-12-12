//! The Publications place's events: opening and making publications, the Shelf's source and
//! pick, every change to the chain, the template, the metadata sheet and the preview tab.

use super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::domain::publish::{ChainEntry, PublicationSpec};
use crate::domain::PostId;
use crate::ui::features::publish::{ChainEvent, MetaInputs, PublishEvent};
use gpui_kit::component::{input::InputState, notification::Notification, WindowExt};
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    pub(super) fn on_publish_event(&mut self, event: PublishEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            PublishEvent::New => self.new_publication(Vec::new(), window, cx),
            PublishEvent::Open(id) => self.open_publication(id, window, cx),
            PublishEvent::Close => self.publish.open = None,
            PublishEvent::Delete(id) => self.confirm_delete_publication(id, window, cx),
            PublishEvent::Source(source) => (self.publish.source, self.publish.picked) = (source, None),
            PublishEvent::Pick(key) => self.publish.picked = Some(key),
            PublishEvent::Chain(change) => self.change_chain(change, window, cx),
            PublishEvent::Template(key) => self.edit_open(|spec| spec.template = key, window, cx),
            PublishEvent::ToggleTemplates => (self.publish.templates_open, self.publish.meta) = (!self.publish.templates_open, None),
            PublishEvent::ToggleMeta => self.toggle_meta(window, cx),
            PublishEvent::PickCover => self.pick_cover(window, cx),
            PublishEvent::ClearCover => self.publish.meta.iter_mut().for_each(|meta| meta.cover = None),
            PublishEvent::SaveMeta => self.save_meta(window, cx),
            PublishEvent::Tab(tab) => self.publish.tab = tab,
            PublishEvent::Publish(format, target) => self.start_publish(format, target, None, window, cx),
            PublishEvent::Republish(index) => self.republish(index, window, cx),
        }
        cx.notify();
    }

    /// Makes a publication holding `posts` (in order), named after the first, and opens it.
    pub(super) fn new_publication(&mut self, posts: Vec<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        let language = self.state.preferences().general.language.code().to_string();
        let title = posts.first().and_then(|id| self.state.get_post(id)).map_or_else(|| t!("publish.untitled").to_string(), |p| crate::domain::publish::book::title_of(&p.content));
        let mut spec = PublicationSpec::titled(&title, &language);
        spec.add_posts(posts);
        match self.state.create_publication(spec) {
            Ok(id) => self.open_publication(id, window, cx),
            Err(error) => crate::ui::feedback::failure(error.to_string(), window, cx),
        }
    }

    /// Changes the open publication with `change`, saying why when it cannot.
    pub(super) fn edit_open(&mut self, change: impl FnOnce(&mut PublicationSpec), window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.publish.open.clone() else { return };
        if let Err(error) = self.state.edit_publication(&id, change) {
            crate::ui::feedback::failure(error.to_string(), window, cx);
        }
    }

    fn change_chain(&mut self, change: ChainEvent, window: &mut Window, cx: &mut Context<Self>) {
        let before = self.chain_before(&change); // U-09: a removed row can be put back
        let block = match (&change, self.publish.picked.clone()) {
            (ChainEvent::AddAll, Some(picked)) => self.collection_posts(&crate::domain::document::CollectionId::new(picked)),
            _ => Vec::new(),
        };
        let interlude = match (&change, &self.publish.fields) {
            (ChainEvent::AddInterlude, Some(fields)) => fields.interlude.read(cx).value().trim().to_string(),
            _ => String::new(),
        };
        if matches!(change, ChainEvent::AddInterlude) {
            if interlude.is_empty() {
                return;
            }
            self.publish.fields.iter().for_each(|fields| fields.interlude.update(cx, |input, cx| input.set_value("", window, cx)));
        }
        self.edit_open(|spec| apply_chain(spec, change, block, &interlude), window, cx);
        self.offer_chain_undo(before, window, cx);
    }

    fn confirm_delete_publication(&mut self, id: PostId, window: &mut Window, cx: &mut Context<Self>) {
        let entity = cx.entity();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (id, entity) = (id.clone(), entity.clone());
            alert.confirm().title(t!("publish.delete_title").to_string()).description(t!("publish.delete_desc").to_string()).ok_text(t!("publish.delete").to_string()).ok_variant(gpui_kit::component::button::ButtonVariant::Danger).cancel_text(t!("publish.keep").to_string()).on_ok(move |_, window, cx| {
                entity.update(cx, |this, cx| this.delete_publication_now(&id, window, cx));
                true
            })
        });
    }

    fn delete_publication_now(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.delete_publication(id) {
            Ok(()) => {
                self.publish.open = self.publish.open.take().filter(|open| open != id);
                self.toast(ToastKind::Confirmation, Notification::info(t!("publish.deleted").to_string()), window, cx);
            }
            Err(error) => crate::ui::feedback::failure(error.to_string(), window, cx),
        }
        cx.notify();
    }

    fn toggle_meta(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.publish.templates_open = false;
        if self.publish.meta.take().is_some() {
            return;
        }
        let Some(spec) = self.publish.open.as_ref().and_then(|id| self.state.publications.spec(id)).cloned() else { return };
        let mut field = |value: &str| {
            let value = value.to_string();
            cx.new(|cx| InputState::new(window, cx).default_value(value))
        };
        let m = &spec.meta;
        self.publish.meta = Some(MetaInputs { title: field(&m.title), subtitle: field(&m.subtitle), author: field(&m.author), language: field(&m.language), licence: field(&m.licence), cover: m.cover.clone() });
    }

    fn save_meta(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(meta) = self.publish.meta.take() else { return };
        let read = |input: &Entity<InputState>| input.read(cx).value().trim().to_string();
        let (title, subtitle, author, language, licence) = (read(&meta.title), read(&meta.subtitle), read(&meta.author), read(&meta.language), read(&meta.licence));
        self.edit_open(move |spec| {
            spec.meta = crate::domain::publish::PubMeta { title, subtitle, author, language, licence, cover: meta.cover };
        }, window, cx);
    }

    fn pick_cover(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let title = t!("publish.meta.pick_cover").to_string();
        cx.spawn_in(window, async move |view, cx| {
            let Some(path) = crate::ui::components::image_picker::pick_image_path(&title).await else { return };
            let _ = view.update(cx, |view, cx| {
                view.publish.meta.iter_mut().for_each(|meta| meta.cover = Some(path.clone()));
                cx.notify();
            });
        }).detach();
    }
}

/// Carries `change` out on `spec`; `block` is the shelf's collection, `interlude` its words.
fn apply_chain(spec: &mut PublicationSpec, change: ChainEvent, block: Vec<PostId>, interlude: &str) {
    match change {
        ChainEvent::Add(id) => drop(spec.add_post(id)),
        ChainEvent::AddAll => drop(spec.add_posts(block)),
        ChainEvent::DropPost { post, at } if !spec.contains(&post) => spec.insert(at, ChainEntry::post(post)),
        ChainEvent::DropPost { .. } => {}
        ChainEvent::Move { from, to } => drop(spec.move_entry(from, to)),
        ChainEvent::MoveUp(i) => drop(spec.move_up(i)), ChainEvent::MoveDown(i) => drop(spec.move_down(i)), // P15
        ChainEvent::Indent(i) => drop(spec.indent(i)),
        ChainEvent::Outdent(i) => drop(spec.outdent(i)),
        ChainEvent::Role(i, role) => spec.set_role(i, role),
        ChainEvent::Pin(i, version) => spec.pin(i, version),
        ChainEvent::Remove(i) => drop(spec.remove(i)),
        ChainEvent::AddSeparator => spec.add_separator(None),
        ChainEvent::AddInterlude => spec.add_interlude(None, interlude),
    }
}
