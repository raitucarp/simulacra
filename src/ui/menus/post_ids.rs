//! Stable identifiers of the post menu's actions and submenus. The inventory test proves each
//! one of the old menu is still reachable; the M1 decision maps every one to its new path.
//! A family (one item per collection, per series, per agent) shares one id; a family with a
//! fixed set of members (AI actions, timers, entry moves) suffixes the member's key.

pub const REPLY: &str = "post.reply";
pub const QUOTE: &str = "post.quote";
pub const MARGIN: &str = "post.margin";

pub const THINK: &str = "post.think";
/// `post.ai.<action key>`, under `post.ai_group.<group key>`.
pub const AI_PREFIX: &str = "post.ai.";
pub const AI_GROUP_PREFIX: &str = "post.ai_group.";
pub const FIND_SIMILAR: &str = "post.find_similar";
pub const BRANCH: &str = "post.branch";
pub const OPEN_IN_ALCHEMY: &str = "post.open_in_alchemy"; // alchemy: a graph reading the post
pub const DESIGN_AGENT: &str = "post.design_agent"; // agent from a description
pub const ASK_AGAIN: &str = "post.ask_again"; // U-17: ask an agent's post again

pub const STUDY: &str = "post.study";
pub const LEARN_ADD_QUESTION: &str = "post.learn.add_question";
pub const LEARN_ADD_ANSWER: &str = "post.learn.add_answer";
pub const LEARN_EDIT: &str = "post.learn.edit";
pub const LEARN_STOP: &str = "post.learn.stop";
pub const LEARN_CONNECTIONS: &str = "post.learn.connections";
pub const WORDS_TO_REVIEW: &str = "post.translation.words";
pub const QUESTION_ASK: &str = "post.question.ask";
pub const QUESTION_RESOLVE: &str = "post.question.resolve";
pub const QUESTION_UNASK: &str = "post.question.unask";
pub const QUESTION_REOPEN: &str = "post.question.reopen";
pub const QUESTION_ANSWERS: &str = "post.question.answers";
pub const ASK_ROOM: &str = "post.question.ask_room";
pub const DEFINE_TERM: &str = "post.glossary.define";
pub const UNDEFINE_TERM: &str = "post.glossary.undefine";
pub const SET_CREDENCE: &str = "post.credence.set";

pub const ORGANIZE: &str = "post.organize";
pub const BOOKMARK: &str = "post.bookmark";
pub const UNBOOKMARK: &str = "post.unbookmark";
pub const COLLECTIONS: &str = "post.collections";
pub const COLLECTION_TOGGLE: &str = "post.collection.toggle";
pub const COLLECTION_NEW: &str = "post.collection.new";
/// Share & copy › Add to publication › a recent publication, or a new one (publications).
pub const PUBLICATIONS: &str = "post.publications";
pub const PUBLICATION_ADD: &str = "post.publication.add";
pub const PUBLICATION_NEW: &str = "post.publication.new";
pub const SERIES: &str = "post.series";
pub const SERIES_ADD: &str = "post.series.add";
pub const SERIES_NEW: &str = "post.series.new";
pub const SERIES_LEAVE: &str = "post.series.leave";
/// If-then posts: "When…then…", a new rule for the post, and `post.rules.edit:<rule>`.
pub const RULES: &str = "post.rules";
pub const RULE_NEW: &str = "post.rules.new";
pub const RULE_EDIT_PREFIX: &str = "post.rules.edit:";
/// Research canvases: "Place on canvas ▸", a canvas in it (`post.canvas.place:<canvas>`) and a new one.
pub const CANVAS: &str = "post.canvas";
pub const CANVAS_PLACE_PREFIX: &str = "post.canvas.place:";
pub const CANVAS_NEW: &str = "post.canvas.new";
/// Pausing every rule on the post, or turning them all back on.
pub const RULE_PAUSE_ALL: &str = "post.rules.pause_all";
pub const RULE_RESUME_ALL: &str = "post.rules.resume_all";
pub const GARDEN: &str = "post.garden";
pub const GARDEN_PLANT: &str = "post.garden.plant";
pub const GARDEN_GROW: &str = "post.garden.grow";
pub const GARDEN_CUT: &str = "post.garden.cut";
pub const GARDEN_RETURN: &str = "post.garden.return";
pub const ENTRY: &str = "post.entry";
/// `post.entry.<state key>`.
pub const ENTRY_PREFIX: &str = "post.entry.";
pub const REPIN_QUOTE: &str = "post.quote.repin";
pub const DISTILL_THREAD: &str = "post.distill.thread";
pub const DISTILL_SUMMARY: &str = "post.distill.summary";
pub const ARCHIVE: &str = "post.archive";
pub const UNARCHIVE: &str = "post.unarchive";
pub const AUTO_ARCHIVE: &str = "post.auto_archive";
/// `post.auto_archive.<choice key>`.
pub const AUTO_ARCHIVE_PREFIX: &str = "post.auto_archive.";
pub const AUTO_DELETE: &str = "post.auto_delete";
pub const AUTO_DELETE_NEVER: &str = "post.auto_delete.never";
/// `post.auto_delete.<delay key>`.
pub const AUTO_DELETE_PREFIX: &str = "post.auto_delete.";

pub const VIEW: &str = "post.view";
pub const TRANSLATE_SHOW: &str = "post.translation.show";
pub const TRANSLATE_ORIGINAL: &str = "post.translation.original";
pub const LENS_FAN: &str = "post.lens";
pub const TRANSCRIBE: &str = "post.voice.transcribe";

pub const SHARE: &str = "post.share";
pub const COPY_TEXT: &str = "post.copy.text";
pub const COPY_LINK: &str = "post.copy.link";
pub const COPY_EMBED: &str = "post.copy.embed";
pub const AUDIENCE: &str = "post.audience";
pub const AUDIENCE_EVERYONE: &str = "post.audience.everyone";
pub const AUDIENCE_ONLY_ME: &str = "post.audience.only_me";
pub const AUDIENCE_AGENT: &str = "post.audience.agent";

pub const EDIT_HISTORY: &str = "post.edit_history";
pub const EDIT: &str = "post.edit";
pub const HISTORY: &str = "post.history";
/// The Text studio; `post.text_studio.<tab>` opens it at a tab.
pub const TEXT_STUDIO: &str = "post.text_studio";
pub const TEXT_STUDIO_PREFIX: &str = "post.text_studio.";
pub const MARK_CORRECTED: &str = "post.correction.corrected";
pub const WITHDRAW_CORRECTION: &str = "post.correction.withdraw";
pub const CHANGED_MIND: &str = "post.mind.open";
pub const UNMARK_MIND: &str = "post.mind.unmark";
pub const RETRACT: &str = "post.correction.retract";

/// Post properties: the submenu, Add property…, `post.property.key.<n>` per recent key, Manage….
pub const PROPERTIES: &str = "post.properties";
pub const PROPERTY_ADD: &str = "post.property.add";
pub const PROPERTY_KEY_PREFIX: &str = "post.property.key.";
pub const PROPERTY_MANAGE: &str = "post.property.manage";

pub const DELETE: &str = "post.delete";

/// Frames: Think ▸ `post.frame.family.<family>` ▸ `post.frame.group.<group>` ▸
/// `post.frame.tool.<tool>`; a frame's or piece's Organize ▸ Frame ▸ (open, ask agents, Move to ▸
/// `post.frame.move.<region>`, to-do or draft, take off) and Add to ▸ `post.frame.add.<region>`.
pub const FRAME: &str = "post.frame";
pub const FRAME_FAMILY_PREFIX: &str = "post.frame.family.";
pub const FRAME_GROUP_PREFIX: &str = "post.frame.group.";
pub const FRAME_TOOL_PREFIX: &str = "post.frame.tool.";
pub const FRAME_OPEN: &str = "post.frame.open";
pub const FRAME_ASK: &str = "post.frame.ask";
pub const FRAME_MOVE: &str = "post.frame.move";
pub const FRAME_MOVE_PREFIX: &str = "post.frame.move.";
pub const FRAME_TODO: &str = "post.frame.todo";
pub const FRAME_DRAFT: &str = "post.frame.draft";
pub const FRAME_REMOVE: &str = "post.frame.remove";
pub const FRAME_ADD: &str = "post.frame.add";
pub const FRAME_ADD_PREFIX: &str = "post.frame.add.";
// Immutable posts and the Versions place: Edit & history › Versions › …, Lock, Ask author to revise › ….
pub const VERSIONS: &str = "post.versions";
pub const VERSION_TIMELINE: &str = "post.versions.timeline";
pub const VERSION_COMPARE: &str = "post.versions.compare";
pub const VERSION_COMPARE_WITH: &str = "post.versions.compare_with";
pub const LOCK_POST: &str = "post.versions.lock";
pub const ASK_REVISE: &str = "post.versions.ask_revise";
pub const REVISE_PREFIX: &str = "post.versions.revise.";
