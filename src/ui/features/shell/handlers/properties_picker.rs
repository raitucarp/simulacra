//! The property picker in the shell: it opens on the key step (or on the post step with a
//! recent key), suggests keys as one is typed, lists the posts matching the search (never the
//! post itself nor a locked one) and saves the property, pinned to the target's current version
//! when asked.

use super::super::view::AppView;
use super::properties::problem_text;
use crate::domain::data::history::SemVer;
use crate::domain::post::properties::{clean_key, suggest_keys, PostProperty, PropertyEdit};
use crate::state::store::PropertySave;
use crate::domain::views::rapid_log::one_line;
use crate::domain::{Post, PostId};
use crate::ui::features::data::tr;
use crate::ui::features::properties::keys::kind_icon;
use crate::ui::features::properties::{Candidate, PickerDialog, PickerStep};
use gpui_kit::*;

/// The most keys and posts the picker suggests.
const SUGGESTIONS: usize = 12;
const CANDIDATES: usize = 8;

impl AppView {
    pub(super) fn open_property_picker(&mut self, id: PostId, key: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let Some(post) = self.state.get_post(&id).filter(|post| !post.is_locked()) else { return };
        let annotation = !self.state.author_of(post).is_human_persona();
        self.clear_property_fields(window, cx);
        let inputs = &self.data.inputs.ideas.properties;
        let (key_input, find_input, note_input) = (inputs.key.clone(), inputs.find.clone(), inputs.note.clone());
        let key = key.map(|key| clean_key(&key)).unwrap_or_default();
        let step = if key.is_empty() { PickerStep::Key } else { PickerStep::Target };
        let focus = if key.is_empty() { key_input.clone() } else { find_input.clone() };
        self.data.ideas.properties.picker = Some(PickerDialog { post_id: id, step, key, key_input, find_input, note_input, suggestions: Vec::new(), candidates: Vec::new(), chosen: None, pin: false, annotation, problem: None });
        self.refresh_property_suggestions(cx);
        self.refresh_property_candidates(cx);
        focus.update(cx, |field, cx| field.focus(window, cx));
    }

    /// The suggestions follow the key typed.
    pub(in crate::ui::features::shell) fn refresh_property_suggestions(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.data.ideas.properties.picker.as_ref() else { return };
        let typed = clean_key(dialog.key_input.read(cx).value().as_ref());
        let uses = self.state.property_key_uses();
        let suggestions = suggest_keys(uses.iter().map(String::as_str), &typed, SUGGESTIONS);
        if let Some(dialog) = self.data.ideas.properties.picker.as_mut() {
            dialog.suggestions = suggestions;
        }
    }

    /// The posts follow the search typed.
    pub(in crate::ui::features::shell) fn refresh_property_candidates(&mut self, cx: &mut Context<Self>) {
        let Some(dialog) = self.data.ideas.properties.picker.as_ref() else { return };
        let words: Vec<String> = dialog.find_input.read(cx).value().split_whitespace().map(str::to_lowercase).collect();
        let owner = dialog.post_id.clone();
        let fits = |post: &&Post| post.id != owner && !post.is_locked() && words.iter().all(|word| post.content.to_lowercase().contains(word));
        let candidates = self.state.current_network_posts().filter(fits).take(CANDIDATES).map(|post| self.property_candidate(post)).collect();
        if let Some(dialog) = self.data.ideas.properties.picker.as_mut() {
            dialog.candidates = candidates;
        }
    }

    fn property_candidate(&self, post: &Post) -> Candidate {
        Candidate { id: post.id.clone(), title: one_line(post), author: self.state.author_of(post).name.clone(), icon: kind_icon(post), version: post.extras.head.as_ref().map(|head| head.version) }
    }

    /// Takes `key` (empty: the one typed) and moves on to the post step.
    pub(super) fn pick_property_key(&mut self, key: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.data.ideas.properties.picker.as_mut() else { return };
        let key = clean_key(if key.is_empty() { dialog.key_input.read(cx).value().to_string() } else { key }.as_str());
        if key.is_empty() {
            dialog.problem = Some(tr("properties.problem.empty_key"));
            return;
        }
        (dialog.key, dialog.step, dialog.problem) = (key, PickerStep::Target, None);
        let find = dialog.find_input.clone();
        find.update(cx, |field, cx| field.focus(window, cx));
    }

    pub(super) fn property_back_to_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.data.ideas.properties.picker.as_mut() else { return };
        (dialog.step, dialog.problem) = (PickerStep::Key, None);
        let (field, key) = (dialog.key_input.clone(), dialog.key.clone());
        field.update(cx, |field, cx| {
            field.set_value(key, window, cx);
            field.focus(window, cx);
        });
    }

    pub(super) fn pick_property_target(&mut self, target: PostId) {
        if let Some(dialog) = self.data.ideas.properties.picker.as_mut() {
            dialog.chosen = if dialog.chosen.as_ref() == Some(&target) { None } else { Some(target) };
        }
    }

    /// The property the picker describes, or what is missing.
    fn picked_property(&self, cx: &App) -> Result<PostProperty, String> {
        let dialog = self.data.ideas.properties.picker.as_ref().ok_or_else(String::new)?;
        let target = dialog.chosen.clone().ok_or_else(|| tr("properties.picker.choose_post"))?;
        let mut property = PostProperty::new(&dialog.key, target.clone());
        if dialog.pin {
            let version = self.state.get_post(&target).and_then(|post| post.extras.head.as_ref()).map_or(SemVer::ORIGINAL, |head| head.version);
            property = property.pinned(version);
        }
        let note = dialog.note_input.read(cx).value().trim().to_string();
        Ok(if note.is_empty() { property } else { property.with_note(&note) })
    }

    pub(super) fn save_property(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(id) = self.data.ideas.properties.picker.as_ref().map(|dialog| dialog.post_id.clone()) else { return };
        let saved = self.picked_property(cx).and_then(|property| self.state.edit_properties(&id, &PropertyEdit::Add(property), jiff::Timestamp::now()).map_err(|problem| problem_text(&problem)));
        match saved {
            Ok(save) => {
                self.data.ideas.properties.picker = None;
                self.clear_property_fields(window, cx);
                if self.data.ideas.properties.manage.is_some() {
                    self.data.ideas.properties.manage = self.manage_dialog(&id);
                }
                self.notify_data(tr(if matches!(save, PropertySave::Annotation) { "properties.toast.annotated" } else { "properties.toast.added" }), window, cx);
            }
            Err(problem) => self.data.ideas.properties.picker.iter_mut().for_each(|dialog| dialog.problem = Some(problem.clone())),
        }
    }
}

