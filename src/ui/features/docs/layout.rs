//! Which panes of the docs screen show: the window's layout class decides (as everywhere), and
//! a pane that would squeeze the text below its narrow measure is left out.

use crate::theme::ThemeTokens;
use crate::ui::responsive::LayoutClass;
use gpui_kit::Pixels;

/// The panes of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocsLayout {
    /// The page tree beside the text (otherwise it is a drawer).
    pub tree: bool,
    /// The contents rail beside the text (otherwise they are listed under the title).
    pub rail: bool,
    /// Tables of many columns are listed cell by cell.
    pub compact: bool,
}

impl DocsLayout {
    /// The layout in a window of `class`, the screen being `width` wide (unknown before the
    /// first frame: the class alone decides).
    pub fn of(class: LayoutClass, width: Option<Pixels>, theme: &ThemeTokens) -> Self {
        let fits = |panes: Pixels| width.is_none_or(|width| width >= panes + theme.reader_measure_narrow_width);
        let tree = !class.is_compact() && fits(theme.docs_tree_width);
        let rail = class == LayoutClass::Wide && fits(theme.docs_tree_width + theme.docs_toc_width);
        let compact = class.is_compact() || width.is_some_and(|width| width < theme.reader_measure_narrow_width);
        Self { tree, rail, compact }
    }
}
