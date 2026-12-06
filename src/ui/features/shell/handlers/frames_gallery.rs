//! Frames in the shell: the "Think it through…" gallery (New menu, palette, a post's menu) and
//! the palette commands that open it on a tool.

use super::super::frames_host::Gallery;
use super::super::view::AppView;
use crate::domain::frames::{Family, ToolKey};
use crate::domain::rules::title_of;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::composer::publish_error_message;
use crate::ui::features::data::tr;
use crate::ui::features::frames::{commands::tool_of, gallery::shown_families, FrameEvent};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

impl AppView {
    /// Opens the gallery, about the post `about` (its first line fills the question), on the
    /// question step of `tool` when one is given.
    pub(in crate::ui::features::shell) fn open_frame_gallery(&mut self, about: Option<crate::domain::PostId>, tool: Option<ToolKey>, window: &mut Window, cx: &mut Context<Self>) {
        let hint = tr("frames.gallery.question_hint");
        let question = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        if let Some(text) = about.as_ref().and_then(|id| self.state.get_post(id)).map(|post| title_of(&post.content)) {
            question.update(cx, |field, cx| field.set_value(text, window, cx));
        }
        let enter = cx.subscribe_in(&question, window, |this: &mut AppView, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.on_frame_event(FrameEvent::StartFromGallery, window, cx);
            }
        });
        let tab = tool.map(ToolKey::family).or_else(|| shown_families().first().copied()).unwrap_or(Family::Decide);
        self.frames.gallery = Some(Gallery { tab, picked: None, about, question, problem: None, _enter: enter });
        if tool.is_some() {
            self.pick_frame_tool(tool, window, cx);
        }
    }

    /// Shows the tools of `tab`.
    pub(in crate::ui::features::shell) fn frame_gallery_tab(&mut self, tab: Family) {
        if let Some(gallery) = &mut self.frames.gallery {
            (gallery.tab, gallery.picked) = (tab, None);
        }
    }

    /// Picks `tool` (its question step shows, the field takes the keyboard) or goes back.
    pub(in crate::ui::features::shell) fn pick_frame_tool(&mut self, tool: Option<ToolKey>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gallery) = &mut self.frames.gallery else { return };
        (gallery.picked, gallery.problem) = (tool.filter(|tool| tool.is_ready()), None);
        if gallery.picked.is_some() {
            gallery.question.update(cx, |field, cx| field.focus(window, cx));
        }
    }

    /// Starts the picked tool's frame on the question typed, and opens its board.
    pub(in crate::ui::features::shell) fn start_from_gallery(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gallery) = &mut self.frames.gallery else { return };
        let Some(tool) = gallery.picked else { return };
        let question = gallery.question.read(cx).value().trim().to_string();
        if question.is_empty() {
            gallery.problem = Some(tr("frames.notice.no_question"));
            return;
        }
        match self.state.start_frame(tool, &question, gallery.about.clone()) {
            Ok(id) => {
                self.frames.gallery = None;
                self.notify_data(tr("frames.notice.started"), window, cx);
                self.open_frame(id, window, cx);
            }
            Err(err) => gallery.problem = Some(publish_error_message(&err)),
        }
    }

    /// "Think it through…" and the palette command of each ready tool.
    pub(crate) fn run_frame_command(&mut self, id: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        self.open_frame_gallery(None, tool_of(id), window, cx);
        cx.notify();
    }
}
