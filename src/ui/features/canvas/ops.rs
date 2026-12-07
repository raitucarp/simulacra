//! What the toolbar and menus do to the board: arrange the selection, add a group around
//! it, colour or fold cards, and switch the side panels and snapping.

use super::panel::CanvasPanel;
use crate::domain::canvas::arrange::{grid, radial, tidy, GAP};
use crate::domain::canvas::geometry::{snap, GRID};
use crate::domain::canvas::{BoardRect, CanvasGroup};
use crate::domain::post::Tint;
use crate::domain::PostId;
use gpui_kit::*;

/// How to arrange cards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrange {
    Grid,
    Tidy,
    Radial,
}

/// Size of a group added where nothing is selected.
const NEW_GROUP: (i32, i32) = (480, 320);

/// A switchable aid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Aid {
    Shelf,
    Minimap,
    Outline,
    Snap,
}

impl CanvasPanel {
    /// The cards an action applies to: the selection, or every card.
    fn targets(&self) -> Vec<PostId> {
        if self.selection.is_empty() { self.spec().map(|spec| spec.posts().cloned().collect()).unwrap_or_default() } else { self.selection.clone() }
    }

    /// Arranges the selection (or every card). Radial keeps the first selected card as the
    /// hub; a lone selected card gathers its connected cards around it.
    pub(super) fn arrange(&mut self, how: Arrange, cx: &mut Context<Self>) {
        let Some(spec) = self.spec() else { return };
        let mut posts = self.targets();
        if how == Arrange::Radial && posts.len() == 1 {
            posts.extend(spec.neighbours(&posts[0]));
        }
        let cards = spec.cards(&posts);
        let placements = match how {
            Arrange::Grid => grid(&cards),
            Arrange::Tidy => tidy(&cards),
            Arrange::Radial => {
                let Some(hub) = posts.first().and_then(|p| spec.item(p)).map(|item| item.rect()) else { return };
                radial(&hub, &cards.into_iter().filter(|(p, _)| Some(p) != posts.first()).collect::<Vec<_>>())
            }
        };
        self.edit(cx, |spec| spec.apply(&placements));
    }

    /// Adds a group around the selection, or at `at` when nothing is selected.
    pub(super) fn add_group(&mut self, at: (i32, i32), cx: &mut Context<Self>) {
        let Some(spec) = self.spec() else { return };
        let rect = spec.bounds_of(&self.selection).map(|b| b.inflated(GAP)).unwrap_or(BoardRect::new(snap(at.0, GRID), snap(at.1, GRID), NEW_GROUP.0, NEW_GROUP.1));
        let id = spec.next_id();
        let parent = spec.groups.iter().filter(|g| g.rect.encloses(&rect)).max_by_key(|g| spec.group_depth(g.id)).map(|g| g.id);
        let label = rust_i18n::t!("canvas.group.new_name").to_string();
        self.edit(cx, |spec| spec.groups.push(CanvasGroup { id, label, rect, tint: Some(Tint::Sky), parent }));
    }

    /// Colours the selected cards.
    pub(super) fn tint_selection(&mut self, tint: Option<Tint>, cx: &mut Context<Self>) {
        let posts = self.selection.clone();
        self.edit(cx, |spec| spec.items.iter_mut().filter(|item| posts.contains(&item.post)).for_each(|item| item.tint = tint));
    }

    /// Folds the selected cards to their title, or opens them when all are folded.
    pub(super) fn toggle_collapse(&mut self, cx: &mut Context<Self>) {
        let posts = self.selection.clone();
        let fold = self.spec().is_some_and(|spec| spec.items.iter().any(|item| posts.contains(&item.post) && !item.collapsed));
        self.edit(cx, |spec| spec.items.iter_mut().filter(|item| posts.contains(&item.post)).for_each(|item| item.collapsed = fold));
    }

    pub(super) fn toggle(&mut self, aid: Aid, cx: &mut Context<Self>) {
        let flag = match aid {
            Aid::Shelf => &mut self.aids.shelf,
            Aid::Minimap => &mut self.aids.minimap,
            Aid::Outline => &mut self.aids.outline,
            Aid::Snap => &mut self.aids.snap,
        };
        *flag = !*flag;
        cx.notify();
    }

    pub(super) fn is_on(&self, aid: Aid) -> bool {
        match aid {
            Aid::Shelf => self.aids.shelf,
            Aid::Minimap => self.aids.minimap,
            Aid::Outline => self.aids.outline,
            Aid::Snap => self.aids.snap,
        }
    }
}
