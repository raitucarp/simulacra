//! `catalog.json`: every Classic illustration key and how to make it in each pack (canvas,
//! aspect, stored size, fit, batch, sheet id, subject, constraints and the expanded prompt of
//! every pack), built by `illustration-catalog` and read by the other tools.

mod assign;
mod build;
pub mod cli;
mod constraints;
mod defaults;
mod labels;
pub mod locale;
mod subjects;
pub mod templates;

pub use build::{build, CatalogInputs};
pub use subjects::Subjects;

use super::keys::EntryInfo;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// A pack's prompt templates (`{subject}`, `{constraints}`, … and `{rows}`, `{cols}`, `{cells}`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Templates {
    pub prompt: String,
    pub sheet_prompt: String,
    /// Whether the built-in placeholder stands in for a missing style guide block.
    pub placeholder: bool,
}

/// A group of keys and its size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub count: usize,
    #[serde(rename = "trait")]
    pub is_trait: bool,
}

/// One Classic key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub key: String,
    pub group: String,
    pub order: usize,
    pub source: String,
    pub canvas: [u32; 2],
    pub aspect: String,
    pub stored: [u32; 2],
    pub fit: String,
    pub layered: bool,
    pub role: String,
    pub generate: bool,
    /// `single`, `sheet2x2` or `sheet3x3`.
    pub batch: String,
    pub sheet: Option<String>,
    pub subject: String,
    /// The sentence a sheet's cells share (`None` for hand-written subjects).
    pub context: Option<String>,
    /// The short description of the key in a sheet prompt.
    pub cell: String,
    pub constraints: Vec<String>,
    /// Pack id → the full prompt of a single.
    #[serde(default)]
    pub prompts: BTreeMap<String, String>,
}

impl Entry {
    /// What processing needs of the entry.
    pub fn info(&self) -> EntryInfo {
        EntryInfo { key: self.key.clone(), group: self.group.clone(), canvas: self.canvas, stored: self.stored, fit: self.fit.clone(), layered: self.layered, blank: !self.generate }
    }
}

/// The key colours layers are drawn in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyColours {
    pub primary: String,
    pub secondary: String,
}

/// The whole catalog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalog {
    pub version: u32,
    #[serde(default)]
    pub about: String,
    pub packs: Vec<String>,
    pub key_colours: KeyColours,
    pub templates: BTreeMap<String, Templates>,
    pub groups: Vec<Group>,
    pub entries: Vec<Entry>,
    /// Families that get entries later (`journey/`, `guides/`) and what they will hold.
    #[serde(default)]
    pub later: BTreeMap<String, String>,
}

impl Catalog {
    /// Reads `catalog.json`.
    pub fn load(path: &Path) -> Result<Catalog, String> {
        super::jsonio::read_json(path)?.ok_or_else(|| format!("no catalog {} (run illustration-catalog)", path.display()))
    }

    /// Key → entry.
    pub fn by_key(&self) -> HashMap<String, Entry> {
        self.entries.iter().map(|entry| (entry.key.clone(), entry.clone())).collect()
    }
}
