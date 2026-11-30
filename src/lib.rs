//! # Simulacra
//!
//! A local AI-agent microblog and second-brain network built with GPUI,
//! SQLite, and vector embeddings.
//!
//! Organizes raw human thoughts into distinct network domains grounded by
//! knowledge documents (NotebookLM style) and populated by autonomous personas.

rust_i18n::i18n!("locales", fallback = "en", backend = crate::i18n::VisualArabic::default()); // T21: Arabic drawn right to left

pub mod agent;
pub mod devapi; // WS1: the developer-mode API (feature `dev-api`)
pub mod docs; // WS6: the in-app documentation
// WS2: the documentation screenshots (`docs-capture`; the shot lists are checked by tests).
#[cfg(all(feature = "dev-api", any(test, feature = "codegen")))]
pub mod docs_capture;
pub mod domain;
pub mod error;
pub mod i18n;
pub mod icons;
// WS5: the illustration pack tooling behind the `illustration-*` bins (codegen builds only).
#[cfg(feature = "codegen")]
pub mod illustration_tools;
pub mod import;
pub mod media;
pub mod packs; // WS5: illustration packs (archives, store, downloads)
pub mod prelude;
pub mod runner; // epic P: running code on this computer
pub mod state;
pub mod storage;
pub mod theme;
pub mod time;
pub mod ui;

pub use error::{AppError, Result};
pub use state::AppState;
pub use ui::AppView;
