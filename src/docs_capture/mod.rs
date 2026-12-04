//! The documentation's screenshots (`docs-capture`): runnable shot lists, run against the app
//! through its developer API on demo data, in both themes, without ever touching the desktop
//! (`docs/capture/README.md`).
//!
//! - [`shot`] and [`step`]: the shot files and their actions; [`check`] validates them.
//! - [`ai`]: the stand-in AI engine served to the shots that ask for it (`"ai": true`).
//! - [`files`]: the sample files of `import` and `{files}`.
//! - [`app`], [`runner`]: starting the app in the background and running the shots.
//! - [`imaging`]: crops, WebP, contact sheets and pixel differences.
//! - [`publish`], [`compare`], [`report`]: the site's images and manifest, and `--compare`.

pub mod check;
pub mod files;
pub mod shot;
pub mod step;
mod targets;

#[cfg(feature = "codegen")]
pub mod args;
#[cfg(feature = "codegen")]
pub mod ai;
#[cfg(feature = "codegen")]
pub mod app;
#[cfg(feature = "codegen")]
pub mod cli;
#[cfg(feature = "codegen")]
pub mod compare;
#[cfg(feature = "codegen")]
mod dump;
#[cfg(feature = "codegen")]
pub mod imaging;
#[cfg(feature = "codegen")]
pub mod publish;
#[cfg(feature = "codegen")]
pub mod report;
#[cfg(feature = "codegen")]
pub mod runner;
#[cfg(feature = "codegen")]
mod take;

#[cfg(test)]
mod tests;

/// The shot lists, the published images and the manifest the site reads, from the repository root.
pub const SHOTS_DIR: &str = "docs/capture/shots";
pub const IMAGES_DIR: &str = "docs/public/screenshots";
/// Sample files the shots import or type the path of.
pub const FILES_DIR: &str = "docs/capture/files";
pub const MANIFEST: &str = "docs/components/screenshots.json";
/// `ui.dump` of every published picture, compared by `--compare`.
pub const DUMPS_DIR: &str = "docs/capture/golden";
/// Contact sheets and comparison reports (never committed).
pub const REVIEW_DIR: &str = "target/docs-capture";
/// The moment the demo data is dated from: every run shows the same day.
pub const NOW: &str = "2026-11-27T10:12:00Z";
