//! The English label and description of a key, where the locale has them.

use super::defaults::LABEL_SEPARATOR;
use crate::illustration_tools::pystr::strip;
use std::collections::HashMap;

/// The locale keys of a group's label and description.
fn lookup_keys(group: &str, stem: &str) -> (String, Option<String>) {
    let both = |label: String, desc: String| (label, Some(desc));
    match group {
        "classes" => both(format!("forge.class.{stem}.name"), format!("forge.class.{stem}.desc")),
        "steps" => both(format!("forge.step.{stem}.label"), format!("forge.step.{stem}.tagline")),
        "palettes" => both(format!("forge.palette.{stem}.name"), format!("forge.palette.{stem}.desc")),
        "palette_steps" => both(format!("forge.palette.{stem}.name"), format!("forge.palette.{stem}.pitch")),
        "palette_categories" => (format!("forge.palette.category.{stem}"), None),
        "settings" => both(format!("prefs.section.{stem}.title"), format!("prefs.section.{stem}.description")),
        "import" => (format!("import.family.{stem}"), None),
        "palace" => (format!("learning.palace.room.{stem}"), None),
        "garden" => (format!("posts.garden.stage.{stem}"), None),
        "doc_kind" => (format!("vault.kind.{stem}"), None),
        _ => both(format!("traits.{group}.{stem}"), format!("traits.{group}.{stem}.desc")),
    }
}

/// `(label, description)` of `group`/`stem`. A trait label written as a code and a name
/// ("INTJ · Architect") keeps only the name, so a prompt never hands the model letters to draw.
pub fn label_and_desc(group: &str, stem: &str, locale: &HashMap<String, String>) -> (Option<String>, Option<String>) {
    if group == "symbols" {
        return (symbol_label(stem, locale), None);
    }
    let (label_key, desc_key) = lookup_keys(group, stem);
    let label = locale.get(&label_key).map(|label| match label.rsplit_once(LABEL_SEPARATOR) {
        Some((_, name)) if !strip(name).is_empty() => strip(name).to_string(),
        _ => label.clone(),
    });
    (label, desc_key.and_then(|key| locale.get(&key).cloned()))
}

/// The label of a bullet-journal symbol: a signifier, or an entry in a state.
fn symbol_label(stem: &str, locale: &HashMap<String, String>) -> Option<String> {
    if let Some(signifier) = locale.get(&format!("symbols.signifier.{stem}")) {
        return Some(format!("the {signifier} signifier"));
    }
    let (entry, state) = stem.split_once('_').unwrap_or((stem, ""));
    let entry_label = locale.get(&format!("symbols.entry.{entry}"));
    let state_label = (!state.is_empty()).then(|| locale.get(&format!("symbols.state.{state}"))).flatten();
    match (entry_label, state_label) {
        (Some(entry), Some(state)) if !entry.is_empty() && !state.is_empty() => Some(format!("a {} that is {}", entry.to_lowercase(), state.to_lowercase())),
        (Some(entry), _) if !entry.is_empty() => Some(format!("a {}", entry.to_lowercase())),
        _ => None,
    }
}
