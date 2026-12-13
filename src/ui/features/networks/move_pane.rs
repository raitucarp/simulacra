//! The move pane: where to, which posts (all, or the threads ticked in the picker), which
//! agents and personas, which documents; and what happens to links and quotes.

use super::draft::MoveDraft;
use super::list::NetworkRow;
use super::parts::{check_row, section, target_pick};
use super::picker::thread_picker;
use super::sheet::NetworksView;
use super::{tr, NetworksEvent};
use crate::theme::ThemeTokens;
use crate::ui::components::{chip_row, choice_chip};
use crate::ui::dev_ids;
use crate::ui::features::data::{sheet_hint, sheet_notice, DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use gpui_kit::*;

fn posts_section(draft: &MoveDraft, view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let chip = |id: &'static str, label: String, on: bool, all: bool| {
        let on_event = on_event.clone();
        choice_chip(id, &label, on, theme, move |window, cx| on_event(DataEvent::Networks(NetworksEvent::AllPosts(all)), window, cx))
    };
    let total: usize = draft.threads.iter().map(|thread| thread.replies + 1).sum();
    let choices = chip_row(theme)
        .child(chip(dev_ids::NETWORKS_ALL_POSTS, crate::i18n::t_count("networks.all_posts", total), draft.all_posts, true))
        .child(chip(dev_ids::NETWORKS_SOME_POSTS, tr("networks.some_posts"), !draft.all_posts, false));
    let picker = (!draft.all_posts).then(|| thread_picker(draft, view.inputs, &view.query, on_event, theme));
    section(tr("networks.posts"), theme).child(choices).children(picker)
}

fn profiles_section(draft: &MoveDraft, view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Option<Div> {
    let rows = view.profiles.iter().map(|(id, name, agent)| {
        let kind = tr(if *agent { "networks.agent" } else { "networks.persona" });
        let element = SharedString::from(format!("{}-{id}", dev_ids::NETWORKS_PROFILE));
        check_row(element, name.clone(), Some(kind), draft.profiles.contains(id), NetworksEvent::ToggleProfile(id.clone()), on_event, theme)
    });
    (!view.profiles.is_empty()).then(|| section(tr("networks.people"), theme).children(rows))
}

fn documents_section(draft: &MoveDraft, view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Option<Div> {
    let rows = view.documents.iter().map(|(id, title)| {
        let element = SharedString::from(format!("{}-{id}", dev_ids::NETWORKS_DOCUMENT));
        check_row(element, title.clone(), None, draft.documents.contains(id), NetworksEvent::ToggleDocument(id.clone()), on_event, theme)
    });
    (!view.documents.is_empty()).then(|| section(tr("networks.documents"), theme).children(rows))
}

/// "3 threads (12 posts), 1 agent and 2 documents go to «Garden»."
pub(super) fn move_summary(draft: &MoveDraft, rows: &[NetworkRow]) -> String {
    let posts = crate::i18n::t_count("networks.count_posts", draft.chosen_posts());
    let people = crate::i18n::t_count("networks.count_people", draft.profiles.len());
    let documents = crate::i18n::t_count("networks.count_documents", draft.documents.len());
    let target = draft.to.as_ref().and_then(|to| rows.iter().find(|row| &row.id == to)).map(|row| row.name.clone()).unwrap_or_default();
    rust_i18n::t!("networks.move_summary", posts = posts, people = people, documents = documents, target = target).to_string()
}

/// The pane.
pub(super) fn move_body(draft: &MoveDraft, view: &NetworksView, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let summary = (draft.to.is_some() && !draft.is_empty()).then(|| sheet_hint(move_summary(draft, &view.rows), theme));
    div()
        .child(target_pick(&view.rows, &draft.from, draft.to.as_ref(), on_event, theme))
        .child(posts_section(draft, view, on_event, theme))
        .children(profiles_section(draft, view, on_event, theme))
        .children(documents_section(draft, view, on_event, theme))
        .child(sheet_notice(LucideIcon::Waypoints, tr("networks.links_note"), theme.accent_brand, theme))
        .children(summary)
}
