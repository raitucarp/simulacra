//! Building the catalog from the Classic SVGs, the subjects, the locale and the style guides.
//! The output is deterministic: the same inputs give the same entries, order and sheet ids.

use super::assign::assign_sheets;
use super::constraints::{constraints_of, join_constraints};
use super::defaults::{self, is_special, NO_TEXT, SINGLE_GROUPS};
use super::subjects::{derive_subject, Subjects};
use super::templates::fill;
use super::{Catalog, Entry, Group, KeyColours, Templates};
use crate::illustration_tools::keys::{aspect_label, entry_info, tint_role, EntryInfo};
use crate::illustration_tools::paths::PACK_IDS;
use crate::illustration_tools::pystr::{rstrip_chars, strip};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

const BLANK_SUBJECT: &str = "intentionally empty layer: nothing to generate";

/// What the catalog is built from.
pub struct CatalogInputs<'a> {
    /// The Classic templates (`assets/illustrations`).
    pub assets: &'a Path,
    pub subjects: &'a Subjects,
    /// Pack id → its templates (every pack of [`PACK_IDS`]).
    pub templates: BTreeMap<String, Templates>,
    pub locale: &'a HashMap<String, String>,
    /// The repository root, for each entry's `source` path.
    pub repo: &'a Path,
}

/// Every `.svg` under `dir` as a key (its path relative to `root` without the extension).
fn svg_keys(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            svg_keys(root, &path, out)?;
        } else if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("svg")) {
            let relative = path.strip_prefix(root).map_err(|e| e.to_string())?.with_extension("");
            out.push(relative.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/"));
        }
    }
    Ok(())
}

/// The groups present, in generation order: the visible ones, the traits (sorted), the late
/// ones, the layered families and the body cards.
fn group_order(groups: &HashSet<String>) -> Vec<String> {
    let mut traits: Vec<&String> = groups.iter().filter(|g| !is_special(g)).collect();
    traits.sort();
    let named = |order: &[&str]| order.iter().map(|g| g.to_string()).collect::<Vec<_>>();
    let mut ordered = named(&defaults::VISIBLE_ORDER);
    ordered.extend(traits.into_iter().cloned());
    for order in [&defaults::LATE_ORDER[..], &defaults::LAYERED_ORDER, &defaults::BODY_ORDER] {
        ordered.extend(named(order));
    }
    ordered.into_iter().filter(|g| groups.contains(g)).collect()
}

/// `single`, `sheet2x2` or `sheet3x3` for a key in a group of `group_size`.
fn batch_of(info: &EntryInfo, group_size: usize) -> &'static str {
    let [width, height] = info.canvas;
    if SINGLE_GROUPS.contains(&info.group.as_str()) || group_size <= 1 || info.blank {
        "single"
    } else if info.layered || (width <= 160 && height <= 120) {
        "sheet3x3"
    } else {
        "sheet2x2"
    }
}

/// The `source` of a key: its SVG relative to the repository, or just `<key>.svg`.
fn source_of(key: &str, inputs: &CatalogInputs) -> String {
    let Ok(relative) = inputs.assets.strip_prefix(inputs.repo) else { return format!("{key}.svg") };
    let folder: Vec<String> = relative.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    if folder.is_empty() {
        format!("{key}.svg")
    } else {
        format!("{}/{key}.svg", folder.join("/"))
    }
}

/// The entry of one key (its sheet and prompts are filled later).
fn make_entry(order: usize, info: &EntryInfo, inputs: &CatalogInputs, sizes: &HashMap<String, usize>) -> Entry {
    let (subject, context, cell) =
        if info.blank { (BLANK_SUBJECT.to_string(), None, BLANK_SUBJECT.to_string()) } else { derive_subject(&info.key, &info.group, inputs.subjects, inputs.locale) };
    Entry {
        key: info.key.clone(),
        group: info.group.clone(),
        order,
        source: source_of(&info.key, inputs),
        canvas: info.canvas,
        aspect: aspect_label(info.canvas),
        stored: info.stored,
        fit: info.fit.clone(),
        layered: info.layered,
        role: tint_role(&info.key).to_string(),
        generate: !info.blank,
        batch: batch_of(info, sizes.get(&info.group).copied().unwrap_or(0)).to_string(),
        sheet: None,
        subject,
        context,
        cell,
        constraints: constraints_of(&info.key, info, inputs.subjects),
        prompts: BTreeMap::new(),
    }
}

/// The single prompt of every pack (the no-text rule left out where a template states it).
fn expand_prompts(entry: &mut Entry, templates: &BTreeMap<String, Templates>) {
    let canvas = format!("{}x{}", entry.canvas[0], entry.canvas[1]);
    for pack in PACK_IDS {
        let template = templates.get(pack).map(|t| t.prompt.as_str()).unwrap_or_default();
        let states_no_text = template.to_lowercase().contains("no text");
        let own = entry.constraints.iter().filter(|c| !(c.as_str() == NO_TEXT && states_no_text));
        let values = [("subject", rstrip_chars(&entry.subject, ". ").to_string()), ("constraints", join_constraints(own)), ("canvas", canvas.clone()), ("aspect", entry.aspect.clone())];
        entry.prompts.insert(pack.to_string(), strip(&fill(template, &values)).to_string());
    }
}

/// The catalog of every Classic key under `inputs.assets`.
pub fn build(inputs: CatalogInputs) -> Result<Catalog, String> {
    let mut keys = Vec::new();
    svg_keys(inputs.assets, inputs.assets, &mut keys)?;
    let mut infos = keys.iter().map(|key| entry_info(key, inputs.assets)).collect::<Result<Vec<_>, _>>()?;
    let groups: HashSet<String> = infos.iter().map(|info| info.group.clone()).collect();
    let order = group_order(&groups);
    let traits: HashSet<String> = groups.iter().filter(|g| !is_special(g)).cloned().collect();
    let mut sizes: HashMap<String, usize> = HashMap::new();
    infos.iter().for_each(|info| *sizes.entry(info.group.clone()).or_default() += 1);
    let rank: HashMap<&String, usize> = order.iter().enumerate().map(|(index, group)| (group, index)).collect();
    infos.sort_by(|a, b| (rank[&a.group], &a.key).cmp(&(rank[&b.group], &b.key)));
    let mut entries: Vec<Entry> = infos.iter().enumerate().map(|(index, info)| make_entry(index, info, &inputs, &sizes)).collect();
    assign_sheets(&mut entries, &traits);
    entries.iter_mut().for_each(|entry| expand_prompts(entry, &inputs.templates));
    let groups = order.iter().map(|g| Group { name: g.clone(), count: sizes[g], is_trait: traits.contains(g) }).collect();
    let later = BTreeMap::from([("journey".to_string(), defaults::LATER_JOURNEY.to_string()), ("guides".to_string(), defaults::LATER_GUIDES.to_string())]);
    Ok(Catalog {
        version: 1,
        about: defaults::ABOUT.to_string(),
        packs: PACK_IDS.iter().map(|p| p.to_string()).collect(),
        key_colours: KeyColours { primary: "#808080".to_string(), secondary: "#00FFFF".to_string() },
        templates: inputs.templates,
        groups,
        entries,
        later,
    })
}
