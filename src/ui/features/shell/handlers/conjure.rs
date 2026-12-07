//! "Agent from a description": the ways in (New ▸, the palette, an empty roster, a post's
//! Think it over ▸ menu) and the dispatch of every sheet event.

use super::super::view::AppView;
use crate::domain::PostId;
use crate::state::forge::conjure::Tweak;
use crate::ui::features::conjure::{example_prompt, tr, ConjureEvent, ConjureMode, ConjureSheet, ConjureStatus, Inspiration};
use gpui_kit::*;

impl AppView {
    /// Opens the sheet with `seed` in the prompt box (not over an open Forge, which has its own
    /// "Describe them in words").
    pub(crate) fn open_conjure(&mut self, mode: ConjureMode, inspiration: Vec<Inspiration>, seed: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.forge.is_some() {
            return;
        }
        self.conjure.cancel_running();
        self.conjure.sheet = Some(ConjureSheet::new(mode, inspiration));
        (self.conjure.held, self.conjure.quiet_ok) = (None, false);
        self.set_conjure_text(seed, window, cx);
        self.conjure.tweak.update(cx, |editor, cx| editor.set_value("", window, cx));
        self.conjure.prompt.update(cx, |editor, cx| editor.focus(window, cx));
        cx.notify();
    }

    /// New ▸ Agent from a description…, the palette and the empty roster.
    pub(crate) fn open_conjure_command(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open_conjure(ConjureMode::One, Vec::new(), String::new(), window, cx);
    }

    /// "Design an agent who would answer this…": the post rides along as inspiration.
    pub(in crate::ui::features::shell) fn open_conjure_for_post(&mut self, id: &PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(id).filter(|post| !post.is_locked()) else { return };
        let inspiration = vec![Inspiration { id: id.clone(), text: post.content.clone() }];
        self.open_conjure(ConjureMode::One, inspiration, tr("from_post.seed"), window, cx);
    }

    pub(in crate::ui::features::shell) fn close_conjure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.conjure.cancel_running();
        self.conjure.sheet = None;
        window.focus(&self.palette.shell_focus, cx);
        cx.notify();
    }

    fn set_conjure_text(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        self.conjure.prompt.update(cx, |editor, cx| editor.set_value(text, window, cx));
    }

    pub(crate) fn on_conjure_event(&mut self, event: ConjureEvent, window: &mut Window, cx: &mut Context<Self>) {
        use ConjureEvent as E;
        match event {
            E::Close => return self.close_conjure(window, cx),
            E::Generate => self.generate_conjure(window, cx),
            E::GenerateAnyway => self.generate_conjure_anyway(window, cx),
            E::RollOffline => self.roll_conjure(cx),
            E::Stop => self.stop_conjure(),
            E::Tweak(tweak) => self.tweak_conjure(tweak, window, cx),
            E::TweakFree => self.tweak_conjure_free(window, cx),
            E::Create => self.create_conjured(window, cx),
            E::OpenInForge => self.open_conjured_in_forge(window, cx),
            E::OpenAiSettings => {
                self.close_conjure(window, cx);
                self.open_ai_settings(window, cx);
            }
            E::Another => self.restart_conjure(window, cx),
            E::PickExample(chip) => {
                if let Some(sheet) = self.conjure.sheet.as_mut() {
                    sheet.example = Some(chip);
                }
                self.set_conjure_text(example_prompt(chip), window, cx);
            }
            other => self.edit_conjure_sheet(other),
        }
        cx.notify();
    }

    /// The knobs, the mode, the posts and the selected card.
    fn edit_conjure_sheet(&mut self, event: ConjureEvent) {
        use ConjureEvent as E;
        if let E::SetMode(mode) = event {
            if self.conjure.sheet.as_ref().is_some_and(|sheet| sheet.mode != mode) {
                self.conjure.cancel_running();
            }
        }
        let Some(sheet) = self.conjure.sheet.as_mut() else { return };
        match event {
            E::SetMode(mode) if sheet.mode != mode => {
                sheet.mode = mode;
                sheet.clear_preview();
            }
            E::SetSurprise(value) => sheet.surprise = value,
            E::SetDetail(value) => sheet.detail = value,
            E::SetPanelSize(size) => sheet.panel_size = size,
            E::RemoveInspiration(index) if index < sheet.inspiration.len() => _ = sheet.inspiration.remove(index),
            E::SelectCard(index) if index < sheet.panel.len() => {
                sheet.selected = index;
                sheet.changed.clear();
            }
            _ => {}
        }
    }

    /// The free-text tweak typed under the chips, then an empty line again.
    fn tweak_conjure_free(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.conjure.tweak.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.conjure.tweak.update(cx, |editor, cx| editor.set_value("", window, cx));
        self.tweak_conjure(Tweak::Free(text), window, cx);
    }

    /// After a celebration: an empty prompt in the same mode.
    fn restart_conjure(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.conjure.sheet.as_mut() {
            *sheet = ConjureSheet::new(sheet.mode, Vec::new());
        }
        self.set_conjure_text(String::new(), window, cx);
        self.conjure.prompt.update(cx, |editor, cx| editor.focus(window, cx));
    }

    fn stop_conjure(&mut self) {
        self.conjure.cancel_running();
        if let Some(sheet) = self.conjure.sheet.as_mut() {
            sheet.status = ConjureStatus::Idle;
        }
    }
}
