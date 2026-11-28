//! The illustration pack tooling (WS5), shared by the `illustration-*` bins and built only with
//! the `codegen` feature (`tools/illustrations/README.md` documents the pipeline).
//!
//! - [`catalog`]: one entry per Classic SVG key, with its canvas, batch, sheet and prompts
//!   (`illustration-catalog`, writing `tools/illustrations/catalog.json`).
//! - [`sheets`]: the reference sprite sheets and their prompts (`illustration-sheets`).
//! - [`imaging`], [`grid`], [`packfile`], [`process`], [`qa`]: keying the magenta backdrop out
//!   of generated images, slicing sheets, fitting, WebP and `pack.json`, and the pack QA
//!   (`illustration-process`).
//! - [`simpack`]: a downloadable `.simpack` of a processed pack (`illustration-simpack`).
//! - [`gemini`]: generating sheets and singles through the Gemini API (`illustration-gemini`).
//! - [`kit`]: the checklist page for generating in Flow by hand and the filing of downloads
//!   into the inbox (`illustration-kit`).
//!
//! The interfaces (keys, canvases, stored sizes, `pack.json`, key colours) are shared with the
//! app's loader in [`crate::domain::packs`] and `ui::illustration::pack`.

pub mod args;
pub mod catalog;
pub mod gemini;
pub mod grid;
pub mod imaging;
pub mod jsonio;
pub mod keys;
pub mod kit;
pub mod packfile;
pub mod palace;
pub mod paths;
pub mod process;
pub mod pystr;
pub mod qa;
pub mod sheets;
pub mod simpack;
pub mod state;

#[cfg(test)]
mod tests;
