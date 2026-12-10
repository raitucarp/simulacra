//! UI architecture organized hierarchically into Atoms, Molecules, Organisms, and Views.

pub mod assets;
pub mod atoms;
pub mod components;
pub mod dev_ids; // WS1: stable element ids for the developer API
pub mod feedback; // U-41, U-29: toasts, the Undo toast and guarded dismiss
pub mod features;
pub mod format;
pub mod icons;
pub mod illustration;
pub mod keymap;
pub mod menus;
pub mod molecules;
pub mod motion;
pub mod organisms;
pub mod render_stats;
pub mod responsive;
pub mod views;

pub use icons::{Lucide, LucideIcon};
pub use views::AppView;
