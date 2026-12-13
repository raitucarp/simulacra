//! Stable element ids for the developer API (WS1, U1.9): the surfaces automation, captures and
//! UI tests target by name (`ui.find {id}`, `snapshot.element {target}`). Each is applied with
//! [`crate::ui::components::DevId::dev_id`] (or is a kit control, which registers itself); a
//! test checks that every id here is used under `src/ui`. Ids ending in `-` or naming a prefix
//! are completed with an item (`post-item-post_3`, `nav:review`, `settings-tab-btn-advanced`).
//!
//! Never rename an id: shot lists and golden dumps name them. Add a new one instead.

use gpui_kit::ElementId;

mod buttons; mod canvas; mod guides; // research canvases
mod journey; mod rows; // WS4; WS2
mod conjure; pub use conjure::*; mod storage; pub use storage::*; mod undo; pub use undo::*; mod networks; pub use networks::*; mod empty; pub use empty::*; mod identity; pub use identity::*; // agent from a description; U-10, U-12: job pills, backup and import actions; U-07, U-09: undo everywhere; P18: empty states with a next step; U-59, U-60: your name, the persona menu
mod frame_maps; pub use frame_maps::*; // frames: map-shaped boards
mod rules; mod frames; mod frames_tree; mod publish; mod workspaces; mod studio; mod properties; mod alchemy; mod versions; mod failures; mod provenance; // if-then posts; frames; publications; the title bar's workspace tabs; the Text studio; post properties; alchemy; immutable posts; failed model calls; provenance
pub use buttons::*; pub use canvas::*; pub use guides::*;
pub use journey::*;
pub use rows::*;
pub use rules::*; pub use frames::*; pub use frames_tree::*; pub use publish::*; pub use workspaces::*; pub use studio::*; pub use properties::*; pub use alchemy::*; pub use versions::*; pub use failures::*; pub use provenance::*;

// Shell regions.
pub const SHELL: &str = "shell";
pub const TITLE_BAR: &str = "title-bar";
pub const TITLE_BAR_DEV_API_BADGE: &str = "title-bar-dev-api-badge";
pub const TITLE_BAR_TOGGLE_LEFT: &str = "toggle-left-sidebar-btn";
pub const TITLE_BAR_TOGGLE_RIGHT: &str = "toggle-right-sidebar-btn";
pub const TITLE_BAR_LANGUAGE: &str = "lang-menu-btn";
pub const TITLE_BAR_SETTINGS: &str = "settings-btn";
pub const TITLE_BAR_APPEARANCE: &str = "appearance-mode-toggle-btn";
/// The ☰ app menu trigger (M1).
pub const TITLE_BAR_APP_MENU: &str = "title-bar-app-menu";
pub const LEFT_SIDEBAR: &str = "left-sidebar";
pub const CENTER: &str = "center-column";
pub const RIGHT_SIDEBAR: &str = "right-sidebar";
pub const RIGHT_DRAWER: &str = "right-drawer";

// Left sidebar: `nav:<tab>` for each place (the tab ids of `nav.go`).
pub const NAV: &str = "nav";
pub const SIDEBAR_SETTINGS: &str = "sidebar-footer-settings";
pub const SIDEBAR_APPEARANCE: &str = "sidebar-footer-appearance";
pub const SIDEBAR_SHORTCUTS: &str = "sidebar-footer-shortcuts";
pub const SIDEBAR_RAIL_AVATAR: &str = "sidebar-rail-avatar";
pub const SIDEBAR_NETWORK_SWITCHER: &str = "sidebar-network-switcher";
/// The open network menu (it hangs under the switcher).
pub const NETWORK_MENU: &str = "ws-network-menu";
pub const SIDEBAR_COLLAPSE: &str = "sidebar-collapse-toggle";
pub const SIDEBAR_NEW: &str = "sidebar-new-button";
pub const SIDEBAR_SEARCH: &str = "sidebar-open-palette";
pub const SIDEBAR_SECTIONS: &str = "sidebar-sections-scroll";
pub const SIDEBAR_USER_CARD: &str = "sidebar-user-card-container";

// Right sidebar.
pub const RIGHT_SIDEBAR_SCROLL: &str = "unified-right-sidebar-scroll-container";
pub const RIGHT_SIDEBAR_CADENCE: &str = "cadence-grid";
pub const RIGHT_SIDEBAR_MINI_GRAPH: &str = "sidebar-mini-graph";
pub const RIGHT_SIDEBAR_UPLOAD_DOC: &str = "sidebar-upload-doc-btn";

// Post cards and their parts, each followed by the post id.
pub const POST_CARD: &str = "post-item-";
pub const POST_QUOTE_CARD: &str = "quote-card-";
pub const POST_LIKE: &str = "like-btn-";
pub const POST_REPLY: &str = "reply-btn-";
pub const POST_REPOST: &str = "repost-btn-";
pub const POST_QUOTE: &str = "quote-btn-";
pub const POST_REFS: &str = "refs-btn-";
pub const POST_SHARE: &str = "share-btn-";
pub const POST_OVERFLOW: &str = "post-overflow-btn-";
pub const FEED_END_CARD: &str = "feed-end-card";
pub const INSPECTOR_OUTLINE: &str = "inspector-outline";

// Overlays: the palette, the composer, Settings (`settings-body-<tab>`, `settings-tab-btn-<tab>`)
// and the welcome dialog.
pub const PALETTE_BACKDROP: &str = "command-palette-backdrop";
pub const PALETTE: &str = "command-palette-card";
pub const PALETTE_RESULTS: &str = "command-palette-results";
pub const COMPOSER_BACKDROP: &str = "composer-modal-backdrop";
pub const COMPOSER: &str = "composer-modal-dialog";
pub const COMPOSER_THREAD: &str = "modal-thread-scroll";
pub const COMPOSER_CANCEL: &str = "modal-cancel-btn";
pub const SETTINGS_BACKDROP: &str = "settings-modal-backdrop";
pub const SETTINGS: &str = "settings-modal-dialog";
pub const SETTINGS_RAIL: &str = "settings-rail";
pub const SETTINGS_PANE: &str = "settings-body";
pub const SETTINGS_TAB: &str = "settings-tab-btn-";
pub const ONBOARDING: &str = "onboarding-dialog";
pub const ONBOARDING_START: &str = "onboarding-start";
pub const ONBOARDING_SKIP: &str = "onboarding-skip";

// Places.
pub const VAULT_BROWSE: &str = "vault-browse";
pub const VAULT_ADD: &str = "vault-add";
pub const VAULT_IMPORT: &str = "vault-import";
pub const VAULT_SUBJECT_INDEX: &str = "vault-subject-index";
pub const VAULT_EDITOR: &str = "vault-editor";
pub const VAULT_ENTRY: &str = "vault-entry";
pub const JOURNAL_AFFECT_GRID: &str = "journal-affect-grid";
pub const LEARN_SHEET: &str = "learn-sheet";
pub const ARENA_START_DEBATE: &str = "arena-start-debate";
pub const FORGE: &str = "agent-forge-root";
pub const MIND_GRAPH: &str = "mind-graph-view";
pub const MIND_GRAPH_CANVAS: &str = "mind-graph-canvas";
pub const INSIGHTS: &str = "insights-root";
pub const INSIGHTS_SCROLL: &str = "insights-scroll";
pub const TASKS: &str = "tasks-root";
pub const SEARCH: &str = "search-page";

// The docs screen (WS6): rows of its tree by page (`docs-page:guides/shell`), results by place,
// "Learn more" links by topic (`learn-more:vault`).
pub const DOCS: &str = "docs-root";
pub const DOCS_TREE: &str = "docs-tree";
pub const DOCS_DRAWER: &str = "docs-drawer";
pub const DOCS_TREE_ROW: &str = "docs-page";
pub const DOCS_READER: &str = "docs-reader";
pub const DOCS_CONTENTS: &str = "docs-contents";
pub const DOCS_CONTENTS_FOLD: &str = "docs-contents-fold";
pub const DOCS_SEARCH: &str = "docs-search";
pub const DOCS_RESULTS: &str = "docs-results";
pub const DOCS_RESULT: &str = "docs-result";
pub const DOCS_ZOOM: &str = "docs-zoom";
pub const DOCS_PAGES: &str = "docs-pages-btn";
pub const DOCS_BACK: &str = "docs-back-btn";
pub const DOCS_FORWARD: &str = "docs-forward-btn";
pub const DOCS_PREVIOUS: &str = "docs-previous";
pub const DOCS_NEXT: &str = "docs-next";
pub const LEARN_MORE: &str = "learn-more";

/// Every catalogued id.
pub const ALL: &[&str] = &[
    SHELL, TITLE_BAR, TITLE_BAR_DEV_API_BADGE, TITLE_BAR_TOGGLE_LEFT, TITLE_BAR_TOGGLE_RIGHT, TITLE_BAR_LANGUAGE, TITLE_BAR_SETTINGS,
    TITLE_BAR_APPEARANCE, TITLE_BAR_APP_MENU, NETWORK_MENU, LEFT_SIDEBAR, CENTER, RIGHT_SIDEBAR, RIGHT_DRAWER, NAV, SIDEBAR_SETTINGS, SIDEBAR_APPEARANCE, SIDEBAR_SHORTCUTS,
    SIDEBAR_RAIL_AVATAR, SIDEBAR_NETWORK_SWITCHER, SIDEBAR_COLLAPSE, SIDEBAR_NEW, SIDEBAR_SEARCH, SIDEBAR_SECTIONS, SIDEBAR_USER_CARD,
    RIGHT_SIDEBAR_SCROLL, RIGHT_SIDEBAR_CADENCE, RIGHT_SIDEBAR_MINI_GRAPH, RIGHT_SIDEBAR_UPLOAD_DOC, POST_CARD, POST_QUOTE_CARD, POST_LIKE,
    POST_REPLY, POST_REPOST, POST_QUOTE, POST_REFS, POST_SHARE, POST_OVERFLOW, FEED_END_CARD, FEED_FILTER_CLEAR, FEED_STREAM, SPARK_CARD, INSPECTOR_OUTLINE, PALETTE_BACKDROP, PALETTE,
    PALETTE_RESULTS, COMPOSER_BACKDROP, COMPOSER, COMPOSER_THREAD, COMPOSER_CANCEL, COMPOSER_ASSIST, COMPOSER_ASSIST_ROW, SETTINGS_BACKDROP, SETTINGS, SETTINGS_RAIL, SETTINGS_PANE,
    SETTINGS_TAB, SETTINGS_USAGE, ONBOARDING, ONBOARDING_START, ONBOARDING_SKIP, VAULT_BROWSE, VAULT_ADD, VAULT_IMPORT, VAULT_SUBJECT_INDEX, VAULT_EDITOR,
    VAULT_ENTRY, JOURNAL_AFFECT_GRID, LEARN_SHEET, ARENA_START_DEBATE, FORGE, MIND_GRAPH, MIND_GRAPH_CANVAS, INSIGHTS, INSIGHTS_SCROLL, TASKS,
    VAULT_CARD, VAULT_ROW, JOURNAL_ENTRY_ROW, REVIEW_ITEM_ROW, ROSTER_ROW, SIDEBAR_ROW, TASK_CARD, SAVED_CHIP, SAVED_ROW, COMPOSER_MORE,
    SEARCH, GUIDE_CARD, GUIDE_GOT_IT, GUIDE_CLOSE, ONBOARDING_BACK, ONBOARDING_NEXT, ONBOARDING_DOT, COACH_MARK, COACH_POPOVER, COACH_GOT_IT,
    JOURNEY, JOURNEY_TAB, JOURNEY_CLASS, JOURNEY_MAP, JOURNEY_LINE, JOURNEY_NODE, JOURNEY_ROAD, JOURNEY_NODE_CARD, JOURNEY_CABINET, JOURNEY_FOREST, JOURNEY_POMODORO, JOURNEY_SETTINGS, POMODORO_TOGGLE, POMODORO_VOID, POMODORO_SKIP, TITLE_BAR_POMODORO, TITLE_BAR_POMODORO_TOGGLE, JOURNEY_WIDGET, JOURNEY_CELEBRATION, CADENCE_VIEW_PICKER, CADENCE_VIEW,
    DOCS, DOCS_TREE, DOCS_DRAWER, DOCS_TREE_ROW, DOCS_READER, DOCS_CONTENTS, DOCS_CONTENTS_FOLD, DOCS_SEARCH, DOCS_RESULTS, DOCS_RESULT, DOCS_ZOOM, DOCS_PAGES, DOCS_BACK, DOCS_FORWARD, DOCS_PREVIOUS, DOCS_NEXT, LEARN_MORE,
    POST_REACTION_ADD, DATA_CORRECTION_SEND, AUTONOMY_TURN_ON, SETTINGS_ABOUT, ABOUT_SUPPORT_KOFI, ABOUT_MAKER_LINK, ABOUT_WEBSITE_LINK, ABOUT_GUIDE_LINK, ABOUT_SOURCE_LINK, COMPOSER_FEELING, COMPOSER_FREE_COMPOSE, COMPOSER_STYLE_TOGGLE, COMPOSER_READABILITY_DISMISS, COMPOSER_SCHEDULE_CLEAR, TOAST_UNDO, TOAST_UNDO_VIEW, COMPOSER_RESTORE_BAR, COMPOSER_RESTORE, COMPOSER_RESTORE_DISCARD, JOURNAL_RESTORE_BAR, JOURNAL_RESTORE, JOURNAL_RESTORE_DISCARD, DISMISS_KEEP_EDITING, DISMISS_DISCARD, DISMISS_SAVE_DRAFT, VAULT_EDITOR_CANCEL, VAULT_EDITOR_SAVE, VAULT_EDITOR_FOOTER, PASTE_CHIP, PASTE_CHIP_SAVE, PASTE_CHIP_DISMISS, VAULT_EMPTY_ADD, VAULT_EMPTY_IMPORT, VAULT_EMPTY_CLEAR, VAULT_ENTRY_BACK, VAULT_ENTRY_READ, VAULT_ENTRY_EDIT, VAULT_ENTRY_MARK, VAULT_ENTRY_DELETE, VAULT_ENTRY_LEARN_PASSAGES, VAULT_ENTRY_LEARN_CONNECTIONS, VAULT_ENTRY_HISTORY, VAULT_ENTRY_QUOTE, VAULT_READER_BACK, VAULT_READER_DONE, VAULT_SORT, VAULT_FILTERS, LEARN_AI, LEARN_ADD, LEARN_SAVE, LEARN_CLOSE, LEARNING_GOAL_BACK, LEARNING_GOAL_REACHED, LEARNING_GOAL_RADAR, LEARNING_GOAL_DELETE, LEARNING_GOAL_CREATE, LEARNING_GOAL_CANCEL, LEARNING_GOAL_PICK_POST, LEARNING_GOALS_NEW, LEARNING_GOALS_WEEKLY, LEARNING_WEEKLY_START, LEARNING_PALACE_WALK, LEARNING_LOCUS_CLEAR, LEARNING_LOCUS_IDEAS, LEARNING_LOCUS_NO_IMAGE, LEARNING_LOCUS_POST, LEARNING_WALK_END, LEARNING_WALK_REVEAL, LEARNING_TUTOR_SEND,
    RULES, RULES_TAB, RULES_NEW, RULES_PAUSE, RULE_CARD, RULE_RECIPE, RULE_RUN, RULE_EDITOR, RULE_TRY, RULE_SAVE, RULE_CANCEL, RULE_WHEN, RULE_INSPECTOR, RULE_RUNS_TOGGLE, RULE_OWN_RUNS, RULE_MARK_CARD, PROPERTY_BLOCK, PROPERTY_PICKER, PROPERTY_MANAGE, PROPERTY_INSPECTOR, PROPERTY_INSPECTOR_TOGGLE, THREAD_REPLIES, LINKS_HERE, THREAD_SCROLL, THREAD_REPLIES_TOGGLE, THREAD_MORE_REPLIES, PROPERTY_TABLE, PROPERTY_TABLE_TOGGLE, GRAPH_PROPERTY_EDGES, FRAMES_SCREEN, FRAMES_LIST, FRAMES_ROW, FRAMES_NEW, FRAME_BOARD, FRAME_BACK, FRAME_ASK, FRAME_HISTORY, FRAME_SLOT, FRAME_SLOT_ASK, FRAME_SLOT_WRITE, FRAME_WRITE_ADD, FRAME_WRITE_CANCEL, FRAME_PIECE, FRAME_PIECE_MENU, FRAME_GALLERY, FRAME_GALLERY_TAB, FRAME_GALLERY_CARD, FRAME_GALLERY_CLOSE, FRAME_GALLERY_BACK, FRAME_GALLERY_START, // if-then posts; post properties; frames (their docs shots)
    STUDIO, STUDIO_SCROLL, STUDIO_CLOSE, STUDIO_TABS, STUDIO_TAB, STUDIO_ADD, STUDIO_STACK, STUDIO_MODIFIER, STUDIO_EMPTY, STUDIO_APPLY_ALL, STUDIO_GUIDE, STUDIO_LENS, STUDIO_LENS_TEXT, STUDIO_WORLD_ADD, STUDIO_PLACE, STUDIO_PLACE_ROW, WORKSPACE_TABS, WORKSPACE_TAB, WORKSPACE_OVERFLOW, WORKSPACE_ADD, WORKSPACE_WELCOME, WORKSPACE_PLACE, WORKSPACE_START, WORKSPACE_RENAME, WORKSPACE_RENAME_SAVE, WORKSPACE_RENAME_CANCEL, // the Text studio; workspaces
    PUBLISH, PUBLISH_LIST, PUBLISH_NEW, PUBLISH_CARD, PUBLISH_BACK, PUBLISH_TEMPLATES, PUBLISH_TEMPLATE, PUBLISH_META, PUBLISH_META_SHEET, PUBLISH_META_COVER, PUBLISH_META_SAVE, PUBLISH_BUTTON, PUBLISH_SHELF, PUBLISH_SHELF_SOURCE, PUBLISH_SHELF_ROW, PUBLISH_SHELF_ALL, PUBLISH_CHAIN, PUBLISH_CHAIN_ROW, PUBLISH_ADD_SEPARATOR, PUBLISH_ADD_INTERLUDE, PUBLISH_PREVIEW, PUBLISH_PREVIEW_TAB, VERSIONS, VERSIONS_TAB, VERSIONS_WHO, VERSIONS_BUMP, VERSIONS_WINDOW, VERSION_ENTRY, VERSION_DIFF, VERSIONS_DIFF_MODE, VERSIONS_RESTORE, VERSIONS_DRAFT_NOTE, POST_VERSION_BADGE, POST_MADE_WITH, BEHIND_POST, BEHIND_ASK_AGAIN, TITLE_BAR_AGENTS_STATUS, TITLE_BAR_AGENTS_WRITING, ROSTER_POSTS_ALONE, ONBOARDING_CONNECT_SETUP, ONBOARDING_CONNECT_TEST, ONBOARDING_CONNECT_AUTONOMY, TITLE_BAR_BACK, TITLE_BAR_FORWARD, FEED_RESULTS_BACK, WORKSPACE_JUMP_PILL, SIDEBAR_DOCS, // publications; versions; provenance; P13; P17
];

/// `<prefix>:<item>`, the id of one item's surface (`nav:review`).
pub fn item(prefix: &str, item: &str) -> ElementId {
    ElementId::Name(format!("{prefix}:{item}").into())
}
