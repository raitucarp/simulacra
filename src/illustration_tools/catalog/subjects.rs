//! Subjects: the hand-written ones of `subjects.json`, else one derived from the group
//! sentence and the key's English label.

use super::defaults::{group_sentence, CONCRETE_GROUPS, TRAIT_SENTENCE};
use super::labels::label_and_desc;
use crate::illustration_tools::keys::{is_layered, layer_of};
use crate::illustration_tools::pystr::{humanize, rstrip_chars, strip};
use serde_json::Value;
use std::collections::HashMap;
use std::path::Path;

/// A hand-written item: its subject and extra constraints.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    pub subject: Option<String>,
    pub constraints: Vec<String>,
}

/// `subjects.json`: group (or layer scope) sentences and per-key items.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Subjects {
    pub groups: HashMap<String, String>,
    pub items: HashMap<String, Item>,
}

impl Subjects {
    /// Reads `subjects.json` (empty when missing).
    pub fn load(path: &Path) -> Result<Subjects, String> {
        let data: Option<Value> = crate::illustration_tools::jsonio::read_json(path)?;
        Ok(data.map(|data| Subjects::from_value(&data)).unwrap_or_default())
    }

    /// The subjects of parsed `subjects.json` data.
    pub fn from_value(data: &Value) -> Subjects {
        let text = |value: &Value| value.as_str().map(str::to_string);
        let object = |name: &str| data.get(name).and_then(Value::as_object).cloned().unwrap_or_default();
        let groups = object("groups").iter().filter_map(|(name, value)| Some((name.clone(), text(value)?))).collect();
        let items = object("items")
            .iter()
            .map(|(key, item)| {
                let constraints = item.get("constraints").and_then(Value::as_array).map(|list| list.iter().filter_map(text).collect()).unwrap_or_default();
                (key.clone(), Item { subject: item.get("subject").and_then(text), constraints })
            })
            .collect();
        Subjects { groups, items }
    }

    /// A group (or scope) sentence, when it is not empty.
    fn sentence(&self, name: &str) -> Option<&str> {
        self.groups.get(name).map(String::as_str).filter(|text| !text.is_empty())
    }
}

/// `(subject, context, cell)`: the full subject of a single prompt, the sentence shared by the
/// whole group (`None` for hand-written subjects) and the short description of a sheet cell.
pub fn derive_subject(key: &str, group: &str, subjects: &Subjects, locale: &HashMap<String, String>) -> (String, Option<String>, String) {
    if let Some(subject) = subjects.items.get(key).and_then(|item| item.subject.as_deref()).filter(|s| !s.is_empty()) {
        let subject = strip(subject).to_string();
        return (subject.clone(), None, subject);
    }
    if is_layered(key) {
        return layer_subject(key, group, subjects);
    }
    let sentence = subjects.sentence(group).or_else(|| group_sentence(group)).unwrap_or(TRAIT_SENTENCE).to_string();
    let lead = rstrip_chars(&sentence, ".").to_string();
    let stem = key.rsplit('/').next().unwrap_or(key);
    let (label, desc) = label_and_desc(group, stem, locale);
    let Some(label) = label.filter(|label| !label.is_empty()) else {
        let cell = humanize(stem);
        return (format!("{lead}: {cell}"), Some(sentence), cell);
    };
    let tail = desc.filter(|d| !d.is_empty()).map(|d| format!(" ({})", rstrip_chars(&d, "."))).unwrap_or_default();
    if CONCRETE_GROUPS.contains(&group) {
        let cell = format!("{label}{tail}");
        return (format!("{lead}: {cell}"), Some(sentence), cell);
    }
    // Unquoted and marked wordless: a quoted name came back drawn as a caption under the icon.
    let cell = format!("a wordless visual metaphor for the idea of {}{tail}", label.to_lowercase());
    (format!("{lead}; this card is {cell}"), Some(sentence), cell)
}

/// The subject of one layer of a layered avatar.
fn layer_subject(key: &str, group: &str, subjects: &Subjects) -> (String, Option<String>, String) {
    let parts: Vec<&str> = key.split('/').collect();
    let layer = layer_of(key).unwrap_or("");
    let scope = format!("{}/{layer}", parts[0]);
    let sentence = subjects.sentence(&scope).or_else(|| subjects.sentence(group)).or_else(|| group_sentence(group)).unwrap_or_default().to_string();
    let owner = if parts[1] == "shared" {
        "the shared non-human".to_string()
    } else if group == "forms" {
        article(&format!("{} non-human", parts[1]))
    } else {
        "a human portrait".to_string()
    };
    let stem = parts[parts.len() - 1];
    let cell = format!("the '{}' variant of the {layer} layer of {owner} avatar", humanize(stem));
    (format!("{cell} ({})", rstrip_chars(&sentence, ".")), Some(sentence), cell)
}

/// `noun` with `a` or `an`.
fn article(noun: &str) -> String {
    let vowel = noun.chars().next().is_none_or(|c| "aeiou".contains(c.to_ascii_lowercase()));
    format!("{}{noun}", if vowel { "an " } else { "a " })
}
