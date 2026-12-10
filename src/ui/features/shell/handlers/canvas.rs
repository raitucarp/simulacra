//! What the canvas screen asks of the shell: keep a board, make or switch canvases, write
//! sticky notes and "why" notes (then open them to edit), bring in a post's replies and
//! quotes, place a post from its menu, and save the board as a picture.

use super::super::view::AppView;
use crate::domain::canvas::arrange::fan_out;
use crate::domain::canvas::geometry::CARD_WIDTH;
use crate::domain::canvas::{CanvasItem, Template};
use crate::domain::PostId;
use crate::error::Result;
use crate::ui::features::canvas::CanvasEvent;
use crate::ui::features::data::tr;
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    pub(in crate::ui::features::shell) fn on_canvas_event(&mut self, event: CanvasEvent, window: &mut Window, cx: &mut Context<Self>) {
        let done = match event {
            CanvasEvent::Save(id, spec) => self.state.save_canvas(&id, spec),
            CanvasEvent::OpenPost(post) => {
                self.select_post(post, window, cx);
                Ok(())
            }
            CanvasEvent::OpenFrame(frame) => {
                self.open_frame(frame, window, cx);
                Ok(())
            }
            CanvasEvent::Switch(id) => {
                self.show_canvas(Some(id));
                Ok(())
            }
            CanvasEvent::New(template) => self.new_canvas(template),
            CanvasEvent::Rename(id) => {
                self.open_post_editor_from(&id, None, window, cx);
                Ok(())
            }
            CanvasEvent::AddSticky(at) => self.write_sticky(at, window, cx),
            CanvasEvent::Expand(post) => self.expand_on_canvas(&post),
            CanvasEvent::WriteWhy(id, link) => self.write_why(&id, link, window, cx),
            CanvasEvent::Export => {
                self.export_canvas(window, cx);
                Ok(())
            }
        };
        if let Err(err) = done {
            crate::ui::feedback::failure(t!("canvas.failed", reason = err.to_string()).to_string(), window, cx);
        }
        self.canvas_changed(cx);
    }

    fn open_canvas(&self) -> Option<PostId> {
        self.canvas.as_ref().and_then(|host| host.open.clone())
    }

    fn show_canvas(&mut self, id: Option<PostId>) {
        if let Some(host) = self.canvas.as_mut() {
            host.open = id;
        }
    }

    fn new_canvas(&mut self, template: Option<Template>) -> Result<()> {
        let id = match template {
            Some(template) => self.state.create_canvas_from(&tr(&template.text_key("name")), template, tr)?,
            None => self.state.create_canvas(&t!("canvas.new.untitled"), Default::default())?,
        };
        self.show_canvas(Some(id));
        Ok(())
    }

    /// A new sticky note at `at`, opened to be written.
    fn write_sticky(&mut self, at: (i32, i32), window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let Some(id) = self.open_canvas() else { return Ok(()) };
        let note = self.state.add_sticky(&id, &t!("canvas.sticky.default"), at)?;
        self.open_post_editor_from(&note, None, window, cx);
        Ok(())
    }

    /// The "why" note of connection `link`, written as a post of the user's and opened.
    fn write_why(&mut self, id: &PostId, link: u32, window: &mut Window, cx: &mut Context<Self>) -> Result<()> {
        let Some(mut spec) = self.state.canvas_spec(id).cloned() else { return Ok(()) };
        let Some(connection) = spec.links.iter_mut().find(|l| l.id == link) else { return Ok(()) };
        let title = |post: &PostId| self.state.get_post(post).map(|p| crate::domain::post::readable_line(&p.content)).unwrap_or_default();
        let text = t!("canvas.why.draft", from = title(&connection.from.post), to = title(&connection.to.post)).to_string();
        let note = self.state.write_note(&text)?;
        connection.why = Some(note.clone());
        self.state.save_canvas(id, spec)?;
        self.open_post_editor_from(&note, None, window, cx);
        Ok(())
    }

    /// The post's replies and quotes, fanned out beside it.
    fn expand_on_canvas(&mut self, post: &PostId) -> Result<()> {
        let Some(id) = self.open_canvas() else { return Ok(()) };
        let Some(mut spec) = self.state.canvas_spec(&id).cloned() else { return Ok(()) };
        let Some(origin) = spec.item(post).map(CanvasItem::rect) else { return Ok(()) };
        let new: Vec<PostId> = self.state.replies_and_quotes(post).into_iter().filter(|p| !spec.holds(p)).collect();
        let taken: Vec<_> = spec.items.iter().map(CanvasItem::rect).collect();
        for (post, (x, y)) in new.iter().zip(fan_out(&origin, new.len(), CARD_WIDTH, &taken)) {
            spec.place(CanvasItem::at(post, x, y));
        }
        self.state.save_canvas(&id, spec)
    }

    /// Places `post` on canvas `id` (a new canvas when `None`) and shows it there.
    pub(in crate::ui::features::shell) fn place_on_canvas(&mut self, post: &PostId, id: Option<PostId>, window: &mut Window, cx: &mut Context<Self>) {
        let placed = match id {
            Some(id) => self.state.place_on_canvas(&id, post).map(|_| id),
            None => self.state.create_canvas(&t!("canvas.new.untitled"), Default::default()).and_then(|id| self.state.place_on_canvas(&id, post).map(|_| id)),
        };
        match placed {
            Ok(id) => {
                self.select_nav(crate::state::NavigationTab::Canvas, window, cx);
                self.show_canvas(Some(id));
                self.canvas_changed(cx);
            }
            Err(err) => crate::ui::feedback::failure(t!("canvas.failed", reason = err.to_string()).to_string(), window, cx),
        }
    }

    fn export_canvas(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((name, svg)) = self.canvas.as_ref().and_then(|host| host.panel.read(cx).export_svg()) else { return };
        cx.spawn_in(window, async move |_, cx| {
            let dialog = rfd::AsyncFileDialog::new().set_file_name(format!("{name}.svg")).add_filter("SVG", &["svg"]);
            let Some(file) = dialog.save_file().await else { return };
            let written = std::fs::write(file.path(), svg);
            let _ = cx.update(|window, cx| match written {
                Ok(()) => {
                    crate::ui::feedback::show(crate::domain::preferences::ToastKind::Confirmation, Notification::success(t!("canvas.exported").to_string()), window, cx);
                }
                Err(err) => crate::ui::feedback::failure(err.to_string(), window, cx),
            });
        })
        .detach();
    }
}
