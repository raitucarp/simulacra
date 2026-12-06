//! Palette-independent sizes of the Publications place.

use crate::theme::ThemeTokens;
use gpui_kit::px;

/// The Shelf and Preview panes beside the chain, a preview page's least height, a template
/// card's picture, a format's picture, one nesting step of the chain and the metadata sheet.
pub(super) fn apply_publish_layout(t: &mut ThemeTokens) {
    set_tokens!(t {
        publish_shelf_width: px(280.0), publish_preview_width: px(360.0), publish_page_min_height: px(420.0),
        publish_card_art_width: px(112.0), publish_format_art_width: px(56.0), publish_indent: px(24.0), publish_meta_width: px(420.0),
    });
}
