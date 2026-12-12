//! Rows and cards with a right-click menu, and the buttons that open a menu.

/// A document on the shelf and in the table, followed by its id.
pub const VAULT_CARD: &str = "vault-card-";
pub const VAULT_ROW: &str = "vault-row-";
/// `journal-entry-row-<n>`, newest first.
pub const JOURNAL_ENTRY_ROW: &str = "journal-entry-row";
/// `review-item-row--<n>`, in list order.
pub const REVIEW_ITEM_ROW: &str = "review-item-row-";
/// `contact-row-<n>-<profile>`.
pub const ROSTER_ROW: &str = "contact-row";
/// `sidebar-row-<section>-<n>` (pinned, recent, source, member).
pub const SIDEBAR_ROW: &str = "sidebar-row-";
/// `tasks-card-<post>-<n>`.
pub const TASK_CARD: &str = "tasks-card";
/// A chip of the saved view (`saved-chip--<n>`) and its rows (`saved-row-<n>`).
pub const SAVED_CHIP: &str = "saved-chip-";
pub const SAVED_ROW: &str = "saved-row";
/// The suggestion popover of a post editor (`@`, `#`, `[[`) and its rows (`composer-assist-row:<n>`).
pub const COMPOSER_ASSIST: &str = "composer-assist";
pub const COMPOSER_ASSIST_ROW: &str = "composer-assist-row";
/// The composer's More menu.
pub const COMPOSER_MORE: &str = "modal-more-options-btn";
/// The usage meter of Settings › AI & Models (P12); its line is `settings-usage:today`.
pub const SETTINGS_USAGE: &str = "settings-usage";
/// P14: the main stream's column, the keyboard's home in the posts (its open post holds the focus).
pub const FEED_STREAM: &str = "feed-stream";
