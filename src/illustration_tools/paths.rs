//! Where the tooling reads and writes by default: everything is relative to the repository
//! the bins were built from, so they work from any directory.

use std::path::{Path, PathBuf};

/// Pack ids the tooling knows (a style guide each in `styles/`).
pub const PACK_IDS: [&str; 4] = ["flat", "clay3d", "cozy", "isometric"];
/// The pack built into the app, written straight to `assets/packs/flat/`.
pub const BUILT_IN_PACK: &str = "flat";

/// The repository root.
pub fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// `tools/illustrations/`.
pub fn tools_dir() -> PathBuf {
    repo_root().join("tools").join("illustrations")
}

/// The Classic SVG templates.
pub fn assets_dir() -> PathBuf {
    repo_root().join("assets").join("illustrations")
}

/// The English locale (trait labels and descriptions).
pub fn locale_en() -> PathBuf {
    repo_root().join("locales").join("en.yml")
}

/// The style guides, `styles/<pack>.md`.
pub fn styles_dir() -> PathBuf {
    tools_dir().join("styles")
}

/// Hand-written subjects and group sentences.
pub fn subjects_file() -> PathBuf {
    tools_dir().join("subjects.json")
}

/// Name, version, description, style and samples of each pack.
pub fn packs_file() -> PathBuf {
    tools_dir().join("packs.json")
}

/// The generated catalog (git-ignored).
pub fn catalog_file() -> PathBuf {
    tools_dir().join("catalog.json")
}

/// Transparent reference renders (`illustration-refs`).
pub fn refs_dir() -> PathBuf {
    tools_dir().join("refs")
}

/// Reference renders on magenta, uploaded to Flow for singles.
pub fn refs_magenta_dir() -> PathBuf {
    tools_dir().join("refs-magenta")
}

/// Downloaded images, `inbox/<pack>/…` (folders starting with `_` are the tools' own).
pub fn inbox_dir() -> PathBuf {
    tools_dir().join("inbox")
}

/// Composed reference sheets, `sheets/<pack>/<id>.{png,txt,json}`.
pub fn sheets_dir() -> PathBuf {
    tools_dir().join("sheets")
}

/// Run state, QA reports, contact sheets and non-built-in packs.
pub fn work_dir() -> PathBuf {
    tools_dir().join("out")
}

/// The chosen style anchors, `anchors/<pack>-N.jpg`.
pub fn anchors_dir() -> PathBuf {
    tools_dir().join("anchors")
}

/// The generation kit: `kit/<pack>.html` checklists and `kit/<pack>.filed.json` ledgers.
pub fn kit_dir() -> PathBuf {
    tools_dir().join("kit")
}

/// The user's Downloads folder (`%USERPROFILE%\Downloads` on Windows, `$HOME/Downloads` elsewhere).
pub fn downloads_dir() -> Option<PathBuf> {
    let home = if cfg!(windows) { std::env::var_os("USERPROFILE") } else { std::env::var_os("HOME") };
    home.map(|home| PathBuf::from(home).join("Downloads"))
}

/// Where a pack's `pack.json` and files live: `<out_root>/<pack>` when given, else
/// `assets/packs/flat` for the built-in pack and `out/packs/<pack>` for the others.
pub fn pack_out_dir(pack: &str, out_root: Option<&Path>) -> PathBuf {
    match out_root {
        Some(root) => root.join(pack),
        None if pack == BUILT_IN_PACK => repo_root().join("assets").join("packs").join(pack),
        None => work_dir().join("packs").join(pack),
    }
}

/// `root` joined with every `/`-separated segment of `relative` (a key or a file path).
pub fn join_key(root: &Path, relative: &str) -> PathBuf {
    relative.split('/').fold(root.to_path_buf(), |dir, segment| dir.join(segment))
}
