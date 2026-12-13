//! Feature-oriented UI modules (one directory per product surface),
//! composed from shared `crate::ui::components`.

pub mod arena;
pub mod beliefs;
pub mod command_palette;
pub mod conjure; // agent from a description
pub mod data; // sb F2
pub mod networks; // U-59: Manage networks
pub mod docs; // WS6: the in-app documentation
pub mod composer;
pub mod day_filter;
pub mod feed;
pub mod forge;
pub mod guides; // visual guides: cards, coach marks
pub mod history; // P17: places visited, Back and Forward
pub mod image_prompt;
pub mod import;
pub mod insights;
pub mod journal;
pub mod journey; // WS4
pub mod media;
pub mod mind_graph;
pub mod onboarding;
pub mod popovers;
pub mod post;
pub mod post_actions;
pub mod properties; // post properties: key → post attributes
pub mod reactions; // epic R
pub mod review;
pub mod roster;
pub mod semantic;
pub mod settings;
pub mod shell;
pub mod sidebar_left;
pub mod sidebar_right;
pub mod symbols; // epic S
pub mod tasks; // D9: the Tasks page
pub mod canvas; // research canvases
pub mod rules; // if-then posts: the Rules screen
pub mod publish; // publications: the Publications place
pub mod versions; // immutable posts: the Versions place
pub mod frames; // the thinking tools: boards, gallery, menus
pub mod alchemy; // the node editor for text
pub mod search; // Q4: the Search page
pub mod splash;
pub mod text_studio; // the Text studio panel
pub mod thinking;
pub mod title_bar;
pub mod vault;
pub mod views; // epic W: the view registry and its views
pub mod workspaces; // the title bar's mode tabs and the place registry
