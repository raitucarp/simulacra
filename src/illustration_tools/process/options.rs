//! The options of a processing run and the context built from them.

use super::Context;
use crate::illustration_tools::args::Args;
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::packfile::{pack_meta, MetaOverrides, PackDir};
use crate::illustration_tools::paths;
use crate::illustration_tools::state::RunState;
use std::path::PathBuf;

const SWITCHES: [&str; 3] = ["all", "check", "force"];
const OPTIONS: [&str; 13] = ["key", "sheet", "inbox", "out-root", "work", "refs", "sheets", "catalog", "assets", "name", "pack-version", "description", "sample"];

/// What to process and where.
#[derive(Debug, Clone)]
pub struct ProcessOptions {
    pub pack: String,
    pub keys: Vec<String>,
    pub sheets: Vec<String>,
    pub all: bool,
    pub check: bool,
    pub force: bool,
    /// Default: `inbox/<pack>`.
    pub inbox: Option<PathBuf>,
    /// Pack folders go to `<dir>/<pack>` (default: `assets/packs/flat` or `out/packs/<pack>`).
    pub out_root: Option<PathBuf>,
    /// State, QA reports and contact sheets.
    pub work: PathBuf,
    pub refs: PathBuf,
    /// Default: `sheets/<pack>`.
    pub sheets_dir: Option<PathBuf>,
    pub catalog: PathBuf,
    pub assets: PathBuf,
    pub overrides: MetaOverrides,
}

impl ProcessOptions {
    /// The defaults for `pack`.
    pub fn new(pack: &str) -> ProcessOptions {
        ProcessOptions {
            pack: pack.to_string(),
            keys: Vec::new(),
            sheets: Vec::new(),
            all: false,
            check: false,
            force: false,
            inbox: None,
            out_root: None,
            work: paths::work_dir(),
            refs: paths::refs_dir(),
            sheets_dir: None,
            catalog: paths::catalog_file(),
            assets: paths::assets_dir(),
            overrides: MetaOverrides::default(),
        }
    }

    /// Parses `<pack> [--key K]... [--sheet ID]... [--all] [--check] [--force] [--inbox DIR] …`.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<ProcessOptions, String> {
        let args = Args::parse(args, &SWITCHES, &OPTIONS)?;
        let [pack] = args.positional.as_slice() else { return Err("usage: illustration-process <pack> [--key K]... [--sheet ID]... [--all] [--check] [--force]".into()) };
        let mut options = ProcessOptions::new(pack);
        (options.keys, options.sheets) = (args.values("key"), args.values("sheet"));
        (options.all, options.check, options.force) = (args.has("all"), args.has("check"), args.has("force"));
        (options.inbox, options.out_root, options.sheets_dir) = (args.path("inbox"), args.path("out-root"), args.path("sheets"));
        options.work = args.path("work").unwrap_or(options.work);
        options.refs = args.path("refs").unwrap_or(options.refs);
        options.catalog = args.path("catalog").unwrap_or(options.catalog);
        options.assets = args.path("assets").unwrap_or(options.assets);
        let samples = args.values("sample");
        options.overrides = MetaOverrides {
            name: args.value("name").map(str::to_string),
            version: args.value("pack-version").map(str::to_string),
            description: args.value("description").map(str::to_string),
            samples: (!samples.is_empty()).then_some(samples),
        };
        Ok(options)
    }
}

/// The context of a run: the pack folder, its state and the catalog entries.
pub fn build_context(options: &ProcessOptions) -> Result<Context, String> {
    let meta = pack_meta(&options.pack, &options.overrides, &paths::packs_file())?;
    let out = paths::pack_out_dir(&options.pack, options.out_root.as_deref());
    let entries = if options.catalog.is_file() { Catalog::load(&options.catalog)?.entries.iter().map(|e| (e.key.clone(), e.info())).collect() } else { Default::default() };
    Ok(Context {
        pack: options.pack.clone(),
        pack_dir: PackDir::open(&out, &options.pack, &meta)?,
        state: RunState::open(&options.work, &options.pack)?,
        inbox: options.inbox.clone().unwrap_or_else(|| paths::inbox_dir().join(&options.pack)),
        refs: options.refs.clone(),
        sheets: options.sheets_dir.clone().unwrap_or_else(|| paths::sheets_dir().join(&options.pack)),
        work: options.work.clone(),
        assets: options.assets.clone(),
        entries,
        force: options.force,
        results: Vec::new(),
    })
}
