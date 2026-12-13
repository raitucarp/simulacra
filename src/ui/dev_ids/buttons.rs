//! Kit buttons of the composer, the vault, learning and Settings › About: they register
//! themselves in the element registry, so these ids only name them for the developer API (see
//! the parent module).

pub const COMPOSER_FEELING: &str = "composer-feeling";
pub const COMPOSER_FREE_COMPOSE: &str = "composer-free-compose";
pub const COMPOSER_STYLE_TOGGLE: &str = "composer-style-toggle";
pub const COMPOSER_READABILITY_DISMISS: &str = "readability-meter-dismiss";
pub const COMPOSER_SCHEDULE_CLEAR: &str = "composer-schedule-clear";
pub const TOAST_UNDO: &str = "toast-undo";
pub const TOAST_UNDO_VIEW: &str = "toast-undo-link";
pub const COMPOSER_RESTORE_BAR: &str = "composer-restore-bar";
pub const COMPOSER_RESTORE: &str = "composer-restore";
pub const COMPOSER_RESTORE_DISCARD: &str = "composer-restore-discard";
pub const JOURNAL_RESTORE_BAR: &str = "journal-restore-bar";
pub const JOURNAL_RESTORE: &str = "journal-restore";
pub const JOURNAL_RESTORE_DISCARD: &str = "journal-restore-discard";
pub const DISMISS_KEEP_EDITING: &str = "dismiss-keep-editing";
pub const DISMISS_DISCARD: &str = "dismiss-discard";
pub const DISMISS_SAVE_DRAFT: &str = "dismiss-save-draft";
pub const VAULT_EDITOR_CANCEL: &str = "vault-editor-cancel";
pub const VAULT_EDITOR_SAVE: &str = "vault-editor-save";
pub const VAULT_EDITOR_FOOTER: &str = "vault-editor-footer";
pub const PASTE_CHIP: &str = "paste-chip";
pub const PASTE_CHIP_SAVE: &str = "paste-chip-save";
pub const PASTE_CHIP_DISMISS: &str = "paste-chip-dismiss";
pub const VAULT_EMPTY_ADD: &str = "vault-empty-add";
pub const VAULT_EMPTY_IMPORT: &str = "vault-empty-import";
pub const VAULT_EMPTY_CLEAR: &str = "vault-empty-clear";
pub const VAULT_ENTRY_BACK: &str = "vault-back";
pub const VAULT_ENTRY_READ: &str = "vault-entry-read";
pub const VAULT_ENTRY_EDIT: &str = "vault-entry-edit";
pub const VAULT_ENTRY_MARK: &str = "vault-entry-mark";
pub const VAULT_ENTRY_DELETE: &str = "vault-entry-delete";
pub const VAULT_ENTRY_LEARN_PASSAGES: &str = "vault-entry-learn-passages";
pub const VAULT_ENTRY_LEARN_CONNECTIONS: &str = "vault-entry-learn-connections";
pub const VAULT_ENTRY_HISTORY: &str = "vault-entry-history";
pub const VAULT_ENTRY_QUOTE: &str = "vault-entry-quote";
pub const VAULT_READER_BACK: &str = "vault-reader-back";
pub const VAULT_READER_DONE: &str = "vault-reader-done";
pub const VAULT_SORT: &str = "vault-sort";
pub const VAULT_FILTERS: &str = "vault-filters";
pub const LEARN_AI: &str = "learn-ai";
pub const LEARN_ADD: &str = "learn-add";
pub const LEARN_SAVE: &str = "learn-save";
pub const LEARN_CLOSE: &str = "learn-close";
pub const LEARNING_GOAL_BACK: &str = "learning-goal-back";
pub const LEARNING_GOAL_REACHED: &str = "learning-goal-reached";
pub const LEARNING_GOAL_RADAR: &str = "learning-goal-radar";
pub const LEARNING_GOAL_DELETE: &str = "learning-goal-delete";
pub const LEARNING_GOAL_CREATE: &str = "learning-goal-create";
pub const LEARNING_GOAL_CANCEL: &str = "learning-goal-cancel";
pub const LEARNING_GOAL_PICK_POST: &str = "learning-goal-pick-post";
pub const LEARNING_GOALS_NEW: &str = "learning-goals-new";
pub const LEARNING_GOALS_WEEKLY: &str = "learning-goals-weekly";
pub const LEARNING_WEEKLY_START: &str = "learning-weekly-start";
pub const LEARNING_PALACE_WALK: &str = "learning-palace-walk";
pub const LEARNING_LOCUS_CLEAR: &str = "learning-locus-clear";
pub const LEARNING_LOCUS_IDEAS: &str = "learning-locus-ideas";
pub const LEARNING_LOCUS_NO_IMAGE: &str = "learning-locus-no-image";
pub const LEARNING_LOCUS_POST: &str = "learning-locus-post";
pub const LEARNING_WALK_END: &str = "learning-walk-end";
pub const LEARNING_WALK_REVEAL: &str = "learning-walk-reveal";
pub const LEARNING_TUTOR_SEND: &str = "learning-tutor-send";
/// A post's "add a reaction" button (`reaction-add-<post>`), and the Retract button of the sheet.
pub const POST_REACTION_ADD: &str = "reaction-add-";
pub const DATA_CORRECTION_SEND: &str = "data-correction-send";
/// Settings › About: the pane, the Ko-fi button and the links to the maker, the website, the
/// guide and the source code.
pub const SETTINGS_ABOUT: &str = "settings-about";
pub const ABOUT_SUPPORT_KOFI: &str = "about-support-kofi";
pub const ABOUT_MAKER_LINK: &str = "about-maker-link";
pub const ABOUT_WEBSITE_LINK: &str = "about-website-link";
pub const ABOUT_GUIDE_LINK: &str = "about-guide-link";
pub const ABOUT_SOURCE_LINK: &str = "about-source-link";
/// "Turn it on" in the "Autonomous posting is off" notice (Review, the celebration, the inspector).
pub const AUTONOMY_TURN_ON: &str = "autonomy-turn-on";
/// The × of the "Tagged #tag" / "Matching words" chip above the stream.
pub const FEED_FILTER_CLEAR: &str = "feed-filter-clear";
/// A card of the right sidebar's sparks feed, `spark-card:<post>`: a click opens its post.
pub const SPARK_CARD: &str = "spark-card";
/// The title bar's AI status chip: whether agents can speak, and its menu of why and what to do (P13).
pub const TITLE_BAR_AGENTS_STATUS: &str = "title-bar-agents-status";
/// The title bar's "2 agents writing…" chip, with who and Pause (P13).
pub const TITLE_BAR_AGENTS_WRITING: &str = "title-bar-agents-writing";
/// An agent's "Posts on their own" switch on its profile card (P13).
pub const ROSTER_POSTS_ALONE: &str = "roster-posts-alone";
/// The title bar's Back and Forward arrows (P17).
pub const TITLE_BAR_BACK: &str = "title-bar-back";
pub const TITLE_BAR_FORWARD: &str = "title-bar-forward";
/// "← Results" above a post opened from the Search page (P17).
pub const FEED_RESULTS_BACK: &str = "feed-results-back";
/// The "Moved to Think" pill after a jump to another workspace (P17).
pub const WORKSPACE_JUMP_PILL: &str = "workspace-jump-pill";
/// The sidebar footer's Documentation button (P17: the docs as a place).
pub const SIDEBAR_DOCS: &str = "sidebar-docs";
