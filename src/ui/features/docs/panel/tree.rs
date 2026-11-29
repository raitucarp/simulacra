//! The tree's state: the folders around the open page unfold by themselves (and fold again once
//! it is left), the reader's own folding stays.

use super::super::actions::DocsAction;
use super::super::tree_rows::{folders_around, tree_rows, TreeKind, TreeRow};
use super::DocsPanel;
use crate::docs::library;
use gpui_kit::*;

impl DocsPanel {
    /// The rows of the tree as it is unfolded.
    pub(in crate::ui::features::docs) fn tree_rows(&self) -> Vec<TreeRow> {
        tree_rows(library().tree(), &self.open_folders)
    }

    /// Unfolds the folders around `slug` and shows its row.
    pub(super) fn show_in_tree(&mut self, slug: &str) {
        for folder in std::mem::take(&mut self.auto_folders) {
            self.open_folders.remove(&folder);
        }
        for folder in folders_around(slug) {
            if self.open_folders.insert(folder.clone()) {
                self.auto_folders.insert(folder);
            }
        }
        self.move_tree_cursor(slug.to_string());
    }

    /// Folds or unfolds a folder; it stays so.
    pub(super) fn toggle_folder(&mut self, path: String) {
        self.auto_folders.remove(&path);
        if !self.open_folders.remove(&path) {
            self.open_folders.insert(path);
        }
    }

    /// Moves the tree's cursor to `row` and keeps it in view.
    pub(super) fn move_tree_cursor(&mut self, row: String) {
        if let Some(at) = self.tree_rows().iter().position(|found| found.key() == Some(row.as_str())) {
            self.tree_scroll.scroll_to_item(at);
        }
        self.tree_cursor = row;
    }

    /// Chooses the tree row `key`: a page opens, a folder opens its page and unfolds.
    pub(in crate::ui::features::docs) fn choose_tree_row(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.tree_rows().into_iter().find(|row| row.key() == Some(key)) else { return };
        match row.kind {
            TreeKind::Page { slug } => self.act(DocsAction::Resume(slug), window, cx),
            TreeKind::Folder { path, has_page: true, .. } if self.history.current() != Some(path.as_str()) => self.act(DocsAction::Resume(path), window, cx),
            TreeKind::Folder { path, .. } => self.act(DocsAction::Folder(path), window, cx),
            TreeKind::Link { href } => self.act(DocsAction::FollowHref(href), window, cx),
            TreeKind::Separator => {}
        }
    }
}
