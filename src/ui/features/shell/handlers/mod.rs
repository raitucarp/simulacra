//! `AppView` event handlers, grouped by responsibility. Each is a small method wired to a
//! UI callback by `super::binder::Binder`.

pub(super) mod appearance;
mod arena;
mod arena_calls;
mod arena_debate;
mod arena_judge;
mod arena_lab;
mod arena_publish;
mod arena_spend; // sb P16
mod arena_sync;
mod beliefs;
mod beliefs_material;
mod capture; mod capture_paste; // U-08: paste anywhere asks first
mod chrome;
mod right_panel;
mod commands;
mod composer_modal; mod composer_posted; mod drafts; // U-42: "Posted · View · Undo", staying in place (U-45); U-02: saved drafts
mod composer_locked; // X3
mod composer_locked_edit; // X5
mod feeling_journal; // M6
mod credentials;
mod devapi; // WS1: the developer API rows of Settings › Advanced
mod data; // sb F2: history, export, snapshots, collections and bookmarks
mod data_export;
mod data_history;
mod data_legend; // S9
mod data_margin; // N2
mod data_branch; // N6
mod data_quote; mod data_ideas; mod toasts; // N7, N6–N10; their toasts
mod data_question; // N9
mod data_series; // N10
mod data_voice; mod data_voice_play; mod data_voice_transcribe; // N11
mod data_ink; // N12
mod data_correction; // N14
mod data_check; mod data_recheck; // N13
mod data_distill; // N15
mod data_thoughts; mod data_lens; mod data_glossary; mod data_glossary_draft; mod data_questions; mod data_mind; mod data_translate; mod data_study_words; // N16–N20
mod data_garden; // N3
mod feed_answer; // N4
mod data_depth; // N5
mod data_posts;
mod data_restore;
mod data_review; // S16
mod data_saved;
mod data_scheduled; mod data_trash; mod networks_sheet; mod networks_actions; mod review_undo; mod todo_undo; mod studio_undo; mod chain_undo; mod workspaces_undo; mod search_undo; // Y4; U-09: the Trash, undoing review answers and ticks
mod data_shelf;
mod data_snapshot; mod data_guard; // U-04: passphrase sheets ask before closing
mod entry_state; // S7
mod todos; // D6: ticking to-dos
mod escape;
mod image_ideas;
mod image_ideas_apply;
mod image_ideas_open;
mod image_ideas_run;
mod conjure; // agent from a description
mod conjure_land;
mod conjure_run;
mod conjure_create;
mod import_flow; mod import_apply; // U-10: imports in the background, with Undo
mod import_sheet;
mod insights; mod history; mod history_restore; // P17: Back and Forward
mod journal;
mod journal_events;
mod journey; mod journey_actions; mod pomodoro; // WS4
mod inspector;
mod lab;
mod learning_data;
mod learning_events;
mod learning_locus;
mod learning_tutor;
mod learning_tutor_run;
mod media;
mod media_pump;
mod file_pump; // L7: scans of attached files
mod relink; // L11: relinking a moved file
mod navigation;
mod networks;
mod onboarding; mod guides; // the tour; the visual guides
mod palette;
mod post_actions;
mod profile_posts; // W7
mod trigger_dialog; // A4
mod manual_runs; // A5
mod post_actions_context;
mod post_actions_output;
mod post_actions_run;
mod post_expiry; // Y7
mod post_lifecycle;
mod rules; mod rules_report; mod canvas; // if-then posts; research canvases
mod versions; mod versions_agents; // immutable posts and the Versions place
mod properties; mod properties_picker; // post properties
mod studio; mod studio_ai; mod studio_apply; // the Text studio
mod frames; mod frames_gallery; mod frames_agents; mod frames_maps; // frames
mod alchemy; mod alchemy_agents; mod alchemy_outputs; // alchemy
mod post_menu;
mod posts;
mod preferences;
mod reactions; // epic R
mod reactions_clap; // R7
mod review_events;
mod review_learn;
mod review_maps;
mod review_quiz;
mod review_sheet;
mod settings_commands;
mod scheduler;
mod symbol_downloads; // S13
pub(in crate::ui::features::shell) use symbol_downloads::DownloadJob;
mod packs; // WS5
mod pack_downloads; // WS5
pub(in crate::ui::features::shell) use pack_downloads::PackDownloadJob;
mod semantic_index;
mod semantic_pump;
mod semantic_search;
mod post_search; // Q4
mod search_table; // post properties: the results as a table
mod code_run; mod code_confirm; // P5
mod semantic_similar;
mod settings; mod settings_close; mod settings_autosave; // U-03: the AI pane saves as you type; closing asks while a credential waits
mod sidebar_nav;
mod simulation;
mod simulation_job;
mod simulation_notices;
mod failed_runs; mod failure_toast; mod ask_again; mod ask_reply; // U-13: failed runs, never posted; the failure toast; U-17: ask an agent again; P18: ask an agent to reply
mod spend; // sb P16: the budget path and ask before spending
pub(super) use spend::{budget_day, SpendResume};
mod spend_dialog;
mod spend_agents; // P12: agents spend too
mod agent_activity; mod connect_test; // P13: who can speak and who is writing; "Test connection"
mod spend_refused;
mod storage; mod storage_rollback; mod backup; // U-11: a failed write is taken back; U-12: backups with media
mod stream; mod stream_keys; // P14: the stream's keyboard
mod thinking;
mod thinking_ai;
mod thinking_argument;
mod thinking_atomic;
mod thinking_credence;
mod thinking_insights;
mod thinking_tensions;
mod thinking_tensions_scan;
mod unlock; // X4: unlocking locked posts
mod unlock_backoff; // X7
mod workspaces; mod workspaces_edit; // the title bar's workspaces
mod personas; mod your_name; // U-60: who the user writes as; U-59: "What should we call you?"
