//! Unit tests for the central state store.

mod action_target;
mod answered;
mod archive;
mod authoring;
mod auto_archive;
mod auto_delete;
mod avatar;
mod canvas;
mod captures;
mod controls;
mod data_fixes;
mod day_filter;
mod entry_state;
mod forge;
mod drafts; // U-02
mod failed_writes; // U-11
mod heartbeat;
mod index;
mod onboarding;
mod scale;
mod text_studio; // the Text studio place
mod lifecycle;
mod posts;
mod profiles;
mod reactions;
mod scheduled;
mod scheduled_queue;
mod symbols;
mod threads;
mod versions; // V3
mod backlinks; // N1
mod margin; // N2
mod garden; // N3
mod branches; // N6
mod pinned; // N7
mod audience; // N8
mod questions; // N9
mod series; // N10
mod voice; // N11
mod ink; // N12
mod corrections; // N14
mod still_true; // N13
mod distill; // N15
mod lens_fans; // N16
mod glossary; // N17
mod open_questions; // N18
mod mind_changes; // N19
mod translations; // N20
mod renderings; // N5
mod version_looks; // V10
mod version_attachments; // V11
mod replied_version; // V12
mod thread_tree; // T4
mod todos; // D6
mod todo_tree; // D7
mod todo_repeat; // D8
mod reminders; // D10
mod delegations; // D12
mod files; // L11
pub(super) mod locked; // X2
mod locked_versions; // X5
mod feelings; // M1
mod feeling_filter; // M4
mod immutable_versions; // immutable posts, agents' revisions, the Versions place
mod properties; // post properties
mod held_versions; // the Versions link: publications, rules and frame boards
mod trash; // U-09
mod networks; mod network_trash; // Manage networks
mod persona_marks; // U-60: likes and reposts per persona
