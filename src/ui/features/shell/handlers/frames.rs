//! Frames in the shell: the one router of [`FrameEvent`]s, opening and closing a board,
//! writing a piece in a slot, and moving, linking, taking off and turning pieces into to-dos
//! or drafted replies.

use super::super::view::AppView;
use crate::domain::frames::Place;
use crate::domain::rules::title_of;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::composer::{publish_error_message, ComposerModalMode};
use crate::ui::features::data::tr;
use crate::ui::features::frames::{FrameEvent, Writing};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

impl AppView {
    /// Routes one frame event.
    pub(in crate::ui::features::shell) fn on_frame_event(&mut self, event: FrameEvent, window: &mut Window, cx: &mut Context<Self>) {
        use FrameEvent as F;
        match event {
            F::OpenGallery(about) => self.open_frame_gallery(about, None, window, cx),
            F::GalleryTab(tab) => self.frame_gallery_tab(tab),
            F::PickTool(tool) => self.pick_frame_tool(tool, window, cx),
            F::StartFromGallery => self.start_from_gallery(window, cx),
            F::CloseGallery => self.frames.gallery = None,
            F::Start { tool, about } => self.start_frame_about(tool, about, window, cx),
            F::Open(id) => self.open_frame(id, window, cx),
            F::Close => (self.frames.board, self.frames.writing, self.frames.map) = (None, None, Default::default()),
            F::History(id) => self.on_versions_menu(crate::ui::features::data::VersionsMenuEvent::Timeline(id), window, cx),
            F::Select(id) => self.select_post(id, window, cx),
            F::WriteIn(place) => self.write_in_frame(place, window, cx),
            F::SubmitPiece => self.submit_frame_piece(window, cx),
            F::CancelWrite => self.frames.writing = None,
            F::Move { frame, piece, place } => { let result = self.state.move_piece(&frame, &piece, place); self.frame_done(result, None, window, cx) }
            F::Remove { frame, piece } => { let result = self.state.remove_piece(&frame, &piece); self.frame_done(result, None, window, cx) }
            F::Link { frame, post, place } => { let result = self.state.link_piece(&frame, &post, place); self.frame_done(result, Some("frames.notice.linked"), window, cx) }
            F::Todo { frame, piece } => { let result = self.state.piece_to_todo(&frame, &piece).map(drop); self.frame_done(result, Some("frames.notice.todo"), window, cx) }
            F::Draft { frame, piece } => self.draft_from_frame(&frame, &piece, window, cx),
            F::AskAgents { frame, place } => self.ask_agents_for_frame(frame, place, window, cx),
            F::Table { frame, edit } => { let result = self.state.edit_table(&frame, &edit); self.frame_done(result, None, window, cx) }
            F::SaveCombination(frame) => { let result = self.state.save_combination(&frame).map(drop); self.frame_done(result, Some("frames.notice.combination"), window, cx) }
            F::Toggle(piece) => { if !self.frames.collapsed.remove(&piece) { self.frames.collapsed.insert(piece); } }
            F::SetMode { frame, mode } => { let result = self.state.set_frame_mode(&frame, mode); self.frame_done(result, None, window, cx) }
            F::Map(event) => self.on_map_event(event, window, cx),
        }
        cx.notify();
    }

    /// Says what a change of a frame did: `done` on success, the error otherwise.
    fn frame_done(&self, result: crate::error::Result<()>, done: Option<&str>, window: &mut Window, cx: &mut Context<Self>) {
        match result {
            Ok(()) => done.into_iter().for_each(|key| self.notify_data(tr(key), window, cx)),
            Err(err) => self.notify_data(publish_error_message(&err), window, cx),
        }
    }

    /// Opens the board of `id` on the timeline (or on the Frames screen, from there), its
    /// question in the inspector.
    pub(in crate::ui::features::shell) fn open_frame(&mut self, id: PostId, window: &mut Window, cx: &mut Context<Self>) {
        if self.state.frame(&id).is_none() {
            return;
        }
        if !matches!(self.state.active_tab, NavigationTab::Timeline | NavigationTab::Frames) {
            self.select_nav(NavigationTab::Timeline, window, cx);
        }
        (self.frames.board, self.frames.last, self.frames.writing) = (Some(id.clone()), Some(id.clone()), None);
        self.frames.map.clear();
        self.select_post(id, window, cx);
    }

    /// Starts a frame about the post `about` at once, its first line the question.
    fn start_frame_about(&mut self, tool: crate::domain::frames::ToolKey, about: PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(question) = self.state.get_post(&about).map(|post| title_of(&post.content)) else { return };
        match self.state.start_frame(tool, &question, Some(about)) {
            Ok(id) => {
                self.notify_data(tr("frames.notice.started"), window, cx);
                self.open_frame(id, window, cx);
            }
            Err(err) => self.notify_data(publish_error_message(&err), window, cx),
        }
    }

    /// Opens the field writing a piece at `place` of the open board.
    fn write_in_frame(&mut self, place: Place, window: &mut Window, cx: &mut Context<Self>) {
        let hint = tr("frames.board.write_hint");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint));
        let enter = cx.subscribe_in(&input, window, |this: &mut AppView, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.on_frame_event(FrameEvent::SubmitPiece, window, cx);
            }
        });
        input.update(cx, |field, cx| field.focus(window, cx));
        self.frames.subscriptions = vec![enter];
        self.frames.writing = Some(Writing { place, input });
    }

    /// Adds the piece written, and keeps the field open for the next one.
    fn submit_frame_piece(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(frame), Some(writing)) = (self.frames.board.clone(), self.frames.writing.as_ref()) else { return };
        let (text, place, input) = (writing.input.read(cx).value().trim().to_string(), writing.place.clone(), writing.input.clone());
        if text.is_empty() {
            return;
        }
        match self.state.add_piece(&frame, place, &text) {
            Ok(_) => input.update(cx, |field, cx| field.set_value("", window, cx)),
            Err(err) => self.notify_data(publish_error_message(&err), window, cx),
        }
    }

    /// Opens the composer replying with what `piece` of `frame` drafts, to read over and post.
    fn draft_from_frame(&mut self, frame: &PostId, piece: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        match self.state.piece_draft(frame, piece) {
            Ok((target, text)) => {
                let Some(target) = self.state.get_post(&target).map(|post| self.state.authored(post)) else { return };
                self.hand_completion_sources(cx);
                self.composer_modal.update(cx, |panel, cx| panel.open_with_text(ComposerModalMode::Reply(Box::new(target)), text, window, cx));
            }
            Err(err) => self.notify_data(publish_error_message(&err), window, cx),
        }
    }
}
