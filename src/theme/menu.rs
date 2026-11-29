//! Measures of the kit's popup menu, in rems: how tall a menu is decides whether it has to
//! scroll (`ui::menus`).

use gpui_kit::{rems, Rems};

/// An item or submenu, a section's heading, a separator and a row with a second line, each with
/// the gap below it.
pub const MENU_ROW: Rems = rems(1.75);
pub const MENU_HEADING: Rems = rems(1.5625);
pub const MENU_SEPARATOR: Rems = rems(0.5);
pub const MENU_TALL_ROW: Rems = rems(3.25);
/// The padding above and below the rows.
pub const MENU_PADDING: Rems = rems(0.5);
/// A scrolling menu is at most this tall, or this share of the window.
pub const MENU_MAX_HEIGHT: Rems = rems(28.125);
pub const MENU_MAX_SHARE: f32 = 0.5;
